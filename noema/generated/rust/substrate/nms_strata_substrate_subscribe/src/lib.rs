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
use nms_std_int::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_definitions::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_ledger::*;
use nms_strata_kernel_ledger_policy::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_read::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_segment_flow::*;
use nms_strata_kernel_segments::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_01c4cef1 {
C0,
C1(Tstrata_substrate_subscribe_Notice),
}
#[derive(Clone)]
pub struct Tstd_Option_01c4cef1 { pub v: Arc<__nm_Tstd_Option_01c4cef1> }

impl Tstd_Option_01c4cef1 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_cf288f347f726d25e() }
}

#[derive(Clone)]
pub enum __nm_Tstrata_substrate_subscribe_Notice {
C0(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId, u64),
C1(Tstrata_types_ObjectTypeId, Tstrata_types_RecordId),
C2(u64),
C3,
C4(Tstrata_types_SettingId, Tstrata_types_SettingLevel),
C5(Tstrata_types_LedgerAccountId, Tstrata_types_LedgerUnit, Tstd_Option_19a690c6, u64),
C6(Tstrata_types_SegmentId, Tstrata_types_PrincipalId, Tstrata_types_SegmentDirection, u64),
}
#[derive(Clone)]
pub struct Tstrata_substrate_subscribe_Notice { pub v: Arc<__nm_Tstrata_substrate_subscribe_Notice> }

impl Tstrata_substrate_subscribe_Notice {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C0(Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, Tstrata_types_RecordId { f_0: 0u64 }, 0u64)) } }
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u(mut a0: Tstrata_types_Selector, mut a1: Tstrata_types_DomainEvent) -> u8 {
let mut r_83: u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_349df6dc::C0 => {
let mut r_5: u8;
let mut x_6: u8;
let mut r_44: u8;
let mut x_45: u8;
let mut r_77: u8;
let mut x_78: u8;
let mut r_81: u8;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c8025b52::C0 => {
r_5 = 1u8;
}
__nm_Tstd_Option_c8025b52::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_EventKind>>;
let mut t_4: Arc<dyn Fn(Tstrata_types_EventKind) -> u8>;
v_0 = __f0;
t_4 = { let __c0 = a1.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_EventKind| -> u8 { k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_EventKind) -> u8>) };
r_5 = k_std_array_any_72a71418_u(t_4, v_0);
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_44 = 1u8;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_7: Arc<Vec<Arc<String>>>;
let mut r_43: u8;
v_7 = __f0;
{ let __nm_s = a1.f_6.clone();
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
let mut v_17: Tstd_Option_ccceeea5;
let mut r_26: u8;
v_17 = __f2.clone();
{ let __nm_s = v_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ccceeea5::C0 => {
r_26 = 0u8;
}
__nm_Tstd_Option_ccceeea5::C1(__f0) => {
let mut v_18: Tstd_Map_8ccc5199;
let mut t_24: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_25: Arc<Vec<Arc<String>>>;
v_18 = __f0;
t_24 = { let __c0 = v_7; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_19(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_25 = k_std_map_values_1b29e7ac(v_18);
r_26 = k_std_array_any_2cbde623_u(t_24, t_25);
}
_ => {
__nm_trap();
}
}
}
r_43 = r_26;
}
_ => {
r_43 = 0u8;
}
}
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e11fcfff::C0 => {
r_77 = 1u8;
}
__nm_Tstd_Option_e11fcfff::C1(__f0) => {
let mut v_46: Arc<Vec<Tstrata_types_LedgerUnit>>;
let mut r_76: u8;
v_46 = __f0;
{ let __nm_s = a1.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
let mut v_66: Tstrata_types_LedgerUnit;
let mut t_75: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8>;
v_66 = __f2;
t_75 = { let __c0 = v_66; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> u8 { k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_73(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8>) };
r_76 = k_std_array_any_21c63fe1_u(t_75, v_46);
}
_ => {
r_76 = 0u8;
}
}
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
if (x_6) != 0 {
let mut r_80: u8;
if (x_45) != 0 {
let mut r_79: u8;
if (x_78) != 0 {
r_79 = 1u8;
} else {
r_79 = 0u8;
}
r_80 = r_79;
} else {
r_80 = 0u8;
}
r_81 = r_80;
} else {
r_81 = 0u8;
}
r_83 = r_81;
}
__nm_Tstd_Option_349df6dc::C1(__f0) => {
r_83 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_83;
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_1(mut cp_2: Tstrata_types_EventBody, mut a0: Tstrata_types_EventKind) -> u8 {
let mut t_3: Arc<String>;
t_3 = k_strata_substrate_subscribe_kind_of_e1c74888(cp_2);
return __nm_seq(&*{a0.f_0}, &*{t_3});
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_19(mut cp_23: Arc<Vec<Arc<String>>>, mut a0: Arc<String>) -> u8 {
let mut t_22: Arc<dyn Fn(Arc<String>) -> u8>;
t_22 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_20(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
return k_std_array_any_2cbde623_u(t_22, cp_23);
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_20(mut cp_21: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_21});
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_73(mut cp_74: Tstrata_types_LedgerUnit, mut a0: Tstrata_types_LedgerUnit) -> u8 {
return k_strata_types_LedgerUnit_eq_f08e7539_u(a0, cp_74);
}

pub fn k_strata_substrate_subscribe_Selector_all_ec27eda1(mut a0: u8) -> Tstrata_types_Selector {
let mut t_0: Tstd_Option_d074abfb;
let mut t_1: Tstd_Option_c8025b52;
let mut t_2: Tstd_Option_349df6dc;
let mut t_3: Tstd_Option_e11fcfff;
let mut t_4: Tstd_Option_fc93d43d;
t_0 = __nm_c710eda39e9737470();
t_1 = __nm_c0e62be7bc3d08fc1();
t_2 = __nm_c47a052872b15098c();
t_3 = __nm_ca60895f54be2a7dd();
t_4 = __nm_c99d0c1fe876cd729();
return Tstrata_types_Selector { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae(mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>>) };
}

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094__nm_init() -> Tstrata_types_Result_35d47933 {
let mut t_0: Arc<Vec<Tstrata_types_EventKind>>;
t_0 = Arc::new(Vec::<Tstrata_types_EventKind>::new());
return Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094() -> Tstrata_types_Result_35d47933 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094, k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7__nm_init() -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7() -> Tstrata_types_Result_e190b6db { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7, k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb__nm_init() -> Tstrata_types_Result_ec18d034 {
let mut t_0: Tstd_Option_fc93d43d;
t_0 = __nm_c99d0c1fe876cd729();
return Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb() -> Tstrata_types_Result_ec18d034 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb, k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31__nm_init() -> Tstrata_types_Result_c0ed982e {
let mut t_0: Tstd_Option_c8025b52;
t_0 = __nm_c0e62be7bc3d08fc1();
return Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31() -> Tstrata_types_Result_c0ed982e { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31, k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4__nm_init() -> Tstrata_types_Result_1842ade8 {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeId>>;
t_0 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
return Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4() -> Tstrata_types_Result_1842ade8 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4, k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13__nm_init() -> Tstrata_types_Result_b7cb754b {
let mut t_0: Tstd_Option_d074abfb;
t_0 = __nm_c710eda39e9737470();
return Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13() -> Tstrata_types_Result_b7cb754b { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13, k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540__nm_init() -> Tstrata_types_Result_31c6ac90 {
return Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(__nm_t0e2370fbe60bb7ca())) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540() -> Tstrata_types_Result_31c6ac90 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540, k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc__nm_init() -> Tstrata_types_Result_35f0b83f {
let mut t_0: Tstd_Option_e11fcfff;
t_0 = __nm_ca60895f54be2a7dd();
return Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc() -> Tstrata_types_Result_35f0b83f { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc, k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d__nm_init() -> Tstrata_types_Result_31c6ac90 {
let mut t_0: Tstd_Option_349df6dc;
t_0 = __nm_c47a052872b15098c();
return Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d() -> Tstrata_types_Result_31c6ac90 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d, k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0__nm_init() -> Tstrata_types_Result_78445723 {
let mut t_0: Arc<Vec<Tstrata_types_SegmentId>>;
t_0 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
return Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0() -> Tstrata_types_Result_78445723 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0, k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e__nm_init() -> Tstrata_types_Result_35f0b83f {
return Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(__nm_tc1bcb656de6a1166())) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e() -> Tstrata_types_Result_35f0b83f { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e, k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae__nm_init() -> Tstrata_types_Result_eb948ebf {
let mut t_0: Arc<Vec<Tstrata_types_LedgerUnit>>;
t_0 = Arc::new(Vec::<Tstrata_types_LedgerUnit>::new());
return Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae() -> Tstrata_types_Result_eb948ebf { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae, k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_tb88911514acc6a09())) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16, k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16__nm_init)) }

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_0(mut cp_1453: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>> {
return { let __c0 = cp_1453; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_1(mut cp_1451: Tstd_Option_fc93d43d, mut cp_1452: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>> {
return { let __c0 = a0; let __c1 = cp_1451; let __c2 = cp_1452; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_115(mut a0: u8) -> u8 {
let mut t_116: Big;
let mut t_117: Big;
let mut t_118: u8;
let mut t_119: Big;
let mut t_120: Big;
let mut t_121: u8;
let mut t_122: u8;
let mut t_123: Big;
let mut t_124: Big;
let mut t_125: u8;
let mut t_126: Big;
let mut t_127: Big;
let mut t_128: u8;
let mut t_129: u8;
let mut t_130: u8;
let mut t_131: Big;
let mut t_132: Big;
let mut t_133: u8;
let mut t_134: Big;
let mut t_135: Big;
let mut t_136: u8;
let mut t_137: u8;
t_116 = Big::S(48i64);
t_117 = __nm_bofu(((a0) as u128));
t_118 = __nm_ble(t_116, t_117);
t_119 = __nm_bofu(((a0) as u128));
t_120 = Big::S(57i64);
t_121 = __nm_ble(t_119, t_120);
t_122 = ((t_118) & (t_121));
t_123 = Big::S(65i64);
t_124 = __nm_bofu(((a0) as u128));
t_125 = __nm_ble(t_123, t_124);
t_126 = __nm_bofu(((a0) as u128));
t_127 = Big::S(70i64);
t_128 = __nm_ble(t_126, t_127);
t_129 = ((t_125) & (t_128));
t_130 = ((t_122) | (t_129));
t_131 = Big::S(97i64);
t_132 = __nm_bofu(((a0) as u128));
t_133 = __nm_ble(t_131, t_132);
t_134 = __nm_bofu(((a0) as u128));
t_135 = Big::S(102i64);
t_136 = __nm_ble(t_134, t_135);
t_137 = ((t_133) & (t_136));
return ((t_130) | (t_137));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_1361(mut cp_1362: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_1362});
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_2(mut cp_1448: Tstd_Option_fc93d43d, mut cp_1449: Tstd_Option_fc93d43d, mut cp_1450: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395> {
return { let __c0 = cp_1448; let __c1 = a0; let __c2 = cp_1449; let __c3 = cp_1450; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Tstrata_types_Result_d86f8395 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_20(mut a0: u8) -> u8 {
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: u8;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: u8;
let mut t_27: u8;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: u8;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: u8;
let mut t_34: u8;
let mut t_35: u8;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: u8;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: u8;
let mut t_42: u8;
t_21 = Big::S(48i64);
t_22 = __nm_bofu(((a0) as u128));
t_23 = __nm_ble(t_21, t_22);
t_24 = __nm_bofu(((a0) as u128));
t_25 = Big::S(57i64);
t_26 = __nm_ble(t_24, t_25);
t_27 = ((t_23) & (t_26));
t_28 = Big::S(65i64);
t_29 = __nm_bofu(((a0) as u128));
t_30 = __nm_ble(t_28, t_29);
t_31 = __nm_bofu(((a0) as u128));
t_32 = Big::S(70i64);
t_33 = __nm_ble(t_31, t_32);
t_34 = ((t_30) & (t_33));
t_35 = ((t_27) | (t_34));
t_36 = Big::S(97i64);
t_37 = __nm_bofu(((a0) as u128));
t_38 = __nm_ble(t_36, t_37);
t_39 = __nm_bofu(((a0) as u128));
t_40 = Big::S(102i64);
t_41 = __nm_ble(t_39, t_40);
t_42 = ((t_38) & (t_41));
return ((t_35) | (t_42));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3(mut cp_4: Tstd_Option_fc93d43d, mut cp_1284: Tstd_Option_fc93d43d, mut cp_1317: Tstd_Option_fc93d43d, mut cp_1346: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395 {
let mut r_1282: Tstrata_types_Result_31c6ac90;
let mut r_1447: Tstrata_types_Result_d86f8395;
{ let __nm_s = cp_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1282 = k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_5: Arc<Vec<Arc<String>>>;
v_5 = __f0;
r_1282 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o0(v_5);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1282;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_31c6ac90::C0(__f0) => {
let mut v_1283: Tstd_Option_349df6dc;
v_1283 = __f0;
r_1447 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o19(cp_1284, cp_1317, cp_1346, a0, v_1283);
}
__nm_Tstrata_types_Result_31c6ac90::C1(__f0) => {
let mut v_1446: Arc<String>;
v_1446 = __f0;
r_1447 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1446)) };
}
_ => {
__nm_trap();
}
}
}
return r_1447;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o0(mut v_5: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_31c6ac90 {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_1281: Tstrata_types_Result_31c6ac90;
let mut r_1282: Tstrata_types_Result_31c6ac90;
t_6 = __nm_bofu((((v_5.len() as u64)) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
r_1281 = k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540();
} else {
r_1281 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o1(v_5);
}
r_1282 = r_1281;
return r_1282;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o1(mut v_5: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_31c6ac90 {
let mut t_9: Tstrata_types_Result_78445723;
let mut t_10: Tstrata_types_Result_78445723;
let mut t_12: u64;
let mut t_13: u64;
let mut r_1280: Tstrata_types_Result_31c6ac90;
let mut r_1281: Tstrata_types_Result_31c6ac90;
t_9 = k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0();
t_10 = t_9;
t_12 = 0u64;
t_13 = (v_5.len() as u64);
'l_L_14: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_11: Arc<String>;
let mut r_1273: Tstrata_types_Result_78445723;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = v_5[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_SegmentId>>;
v_15 = __f0;
r_1273 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o2(t_11, v_15);
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
let mut v_1272: Arc<String>;
v_1272 = __f0;
r_1273 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1272)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_1273;
t_12 = (t_12).wrapping_add(1u64);
}
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
let mut v_1274: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_1275: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_1276: Tstd_Set_0b61d4a8;
let mut t_1277: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_1278: Tstd_Option_349df6dc;
v_1274 = __f0;
t_1275 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_1276 = k_std_set_of_array_5d69e94c_u(t_1275, v_1274);
t_1277 = k_std_set_elements_401a9c15(t_1276);
t_1278 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C1(t_1277)) };
r_1280 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_1278)) };
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
let mut v_1279: Arc<String>;
v_1279 = __f0;
r_1280 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(v_1279)) };
}
_ => {
__nm_trap();
}
}
}
r_1281 = r_1280;
return r_1281;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o10(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_358: Big;
let mut t_359: Big;
let mut t_360: u8;
let mut t_361: Big;
let mut t_362: Big;
let mut t_363: u8;
let mut t_364: Big;
let mut t_365: Big;
let mut t_366: u8;
let mut t_367: Big;
let mut t_368: Big;
let mut t_369: u8;
let mut t_370: u8;
let mut r_808: Tstd_Option_ac72a09a;
let mut r_1258: Tstd_Option_ac72a09a;
t_358 = Big::S(0i64);
t_359 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_358.clone(), Big::S(0i64))) | (__nm_ble(t_359, t_358.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_360 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_358)) as u64));
t_361 = __nm_bofu(((t_360) as u128));
t_362 = Big::S(123i64);
t_363 = __nm_beq(t_361, t_362);
t_364 = Big::S(37i64);
t_365 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_364.clone(), Big::S(0i64))) | (__nm_ble(t_365, t_364.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_366 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_364)) as u64));
t_367 = __nm_bofu(((t_366) as u128));
t_368 = Big::S(125i64);
t_369 = __nm_beq(t_367, t_368);
t_370 = ((t_363) & (t_369));
if (t_370) != 0 {
r_808 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o11(t_11);
} else {
r_808 = __nm_ce976b50b3a22bcf2();
}
r_1258 = r_808;
return r_1258;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o11(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_371: Big;
let mut t_372: Big;
let mut t_373: Big;
let mut t_374: u64;
let mut t_375: Arc<String>;
let mut t_376: Big;
let mut t_377: Big;
let mut t_378: u8;
let mut t_379: Big;
let mut t_380: Big;
let mut t_381: u8;
let mut t_382: Big;
let mut t_383: Big;
let mut t_384: Big;
let mut t_385: u64;
let mut t_386: Arc<String>;
let mut t_387: Big;
let mut t_388: Big;
let mut t_389: u8;
let mut t_390: Big;
let mut t_391: Big;
let mut t_392: u8;
let mut t_393: u8;
let mut t_394: Big;
let mut t_395: Big;
let mut t_396: Big;
let mut t_397: u64;
let mut t_398: Arc<String>;
let mut t_399: Big;
let mut t_400: Big;
let mut t_401: u8;
let mut t_402: Big;
let mut t_403: Big;
let mut t_404: u8;
let mut t_405: u8;
let mut t_406: Big;
let mut t_407: Big;
let mut t_408: Big;
let mut t_409: u64;
let mut t_410: Arc<String>;
let mut t_411: Big;
let mut t_412: Big;
let mut t_413: u8;
let mut t_414: Big;
let mut t_415: Big;
let mut t_416: u8;
let mut t_417: u8;
let mut r_807: Tstd_Option_ac72a09a;
let mut r_808: Tstd_Option_ac72a09a;
t_371 = Big::S(1i64);
t_372 = Big::S(36i64);
t_373 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_371.clone(), Big::S(0i64))) | (((__nm_blt(t_372.clone(), Big::S(0i64))) | (((__nm_blt(t_373.clone(), t_371.clone())) | (__nm_blt(__nm_bsub(t_373.clone(), t_371.clone()), t_372.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_374 = (((__nm_btos(t_371.clone())) as u64)).wrapping_add(((__nm_btos(t_372.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_371.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_374)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_375 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_371)) as u64), ((__nm_btos(t_372)) as u64));
t_376 = Big::S(8i64);
t_377 = __nm_bofu(((__nm_sblen(&*{t_375.clone()})) as u128));
if (((__nm_blt(t_376.clone(), Big::S(0i64))) | (__nm_ble(t_377, t_376.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_378 = __nm_sbat(&*{t_375}, ((__nm_btos(t_376)) as u64));
t_379 = __nm_bofu(((t_378) as u128));
t_380 = Big::S(45i64);
t_381 = __nm_beq(t_379, t_380);
t_382 = Big::S(1i64);
t_383 = Big::S(36i64);
t_384 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_382.clone(), Big::S(0i64))) | (((__nm_blt(t_383.clone(), Big::S(0i64))) | (((__nm_blt(t_384.clone(), t_382.clone())) | (__nm_blt(__nm_bsub(t_384.clone(), t_382.clone()), t_383.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_385 = (((__nm_btos(t_382.clone())) as u64)).wrapping_add(((__nm_btos(t_383.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_382.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_385)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_386 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_382)) as u64), ((__nm_btos(t_383)) as u64));
t_387 = Big::S(13i64);
t_388 = __nm_bofu(((__nm_sblen(&*{t_386.clone()})) as u128));
if (((__nm_blt(t_387.clone(), Big::S(0i64))) | (__nm_ble(t_388, t_387.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_389 = __nm_sbat(&*{t_386}, ((__nm_btos(t_387)) as u64));
t_390 = __nm_bofu(((t_389) as u128));
t_391 = Big::S(45i64);
t_392 = __nm_beq(t_390, t_391);
t_393 = ((t_381) & (t_392));
t_394 = Big::S(1i64);
t_395 = Big::S(36i64);
t_396 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_394.clone(), Big::S(0i64))) | (((__nm_blt(t_395.clone(), Big::S(0i64))) | (((__nm_blt(t_396.clone(), t_394.clone())) | (__nm_blt(__nm_bsub(t_396.clone(), t_394.clone()), t_395.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_397 = (((__nm_btos(t_394.clone())) as u64)).wrapping_add(((__nm_btos(t_395.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_394.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_397)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_398 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_394)) as u64), ((__nm_btos(t_395)) as u64));
t_399 = Big::S(18i64);
t_400 = __nm_bofu(((__nm_sblen(&*{t_398.clone()})) as u128));
if (((__nm_blt(t_399.clone(), Big::S(0i64))) | (__nm_ble(t_400, t_399.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_401 = __nm_sbat(&*{t_398}, ((__nm_btos(t_399)) as u64));
t_402 = __nm_bofu(((t_401) as u128));
t_403 = Big::S(45i64);
t_404 = __nm_beq(t_402, t_403);
t_405 = ((t_393) & (t_404));
t_406 = Big::S(1i64);
t_407 = Big::S(36i64);
t_408 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_406.clone(), Big::S(0i64))) | (((__nm_blt(t_407.clone(), Big::S(0i64))) | (((__nm_blt(t_408.clone(), t_406.clone())) | (__nm_blt(__nm_bsub(t_408.clone(), t_406.clone()), t_407.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_409 = (((__nm_btos(t_406.clone())) as u64)).wrapping_add(((__nm_btos(t_407.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_406.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_409)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_410 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_406)) as u64), ((__nm_btos(t_407)) as u64));
t_411 = Big::S(23i64);
t_412 = __nm_bofu(((__nm_sblen(&*{t_410.clone()})) as u128));
if (((__nm_blt(t_411.clone(), Big::S(0i64))) | (__nm_ble(t_412, t_411.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_413 = __nm_sbat(&*{t_410}, ((__nm_btos(t_411)) as u64));
t_414 = __nm_bofu(((t_413) as u128));
t_415 = Big::S(45i64);
t_416 = __nm_beq(t_414, t_415);
t_417 = ((t_405) & (t_416));
if (t_417) != 0 {
r_807 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o12(t_11);
} else {
r_807 = __nm_ce976b50b3a22bcf2();
}
r_808 = r_807;
return r_808;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o12(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_441: Arc<dyn Fn(u8) -> u8>;
let mut t_442: Big;
let mut t_443: Big;
let mut t_444: Big;
let mut t_445: u64;
let mut t_446: Arc<String>;
let mut t_447: Big;
let mut t_448: Big;
let mut t_449: Big;
let mut t_450: u64;
let mut t_451: Arc<String>;
let mut t_452: Big;
let mut t_453: Big;
let mut t_454: Big;
let mut t_455: u64;
let mut t_456: Arc<String>;
let mut t_457: Big;
let mut t_458: Big;
let mut t_459: Big;
let mut t_460: u64;
let mut t_461: Arc<String>;
let mut t_462: Arc<String>;
let mut t_463: Big;
let mut t_464: Big;
let mut t_465: Big;
let mut t_466: u64;
let mut t_467: Arc<String>;
let mut t_468: Big;
let mut t_469: Big;
let mut t_470: Big;
let mut t_471: u64;
let mut t_472: Arc<String>;
let mut t_473: Arc<String>;
let mut t_474: Big;
let mut t_475: Big;
let mut t_476: Big;
let mut t_477: u64;
let mut t_478: Arc<String>;
let mut t_479: Big;
let mut t_480: Big;
let mut t_481: Big;
let mut t_482: u64;
let mut t_483: Arc<String>;
let mut t_484: Arc<String>;
let mut t_485: Big;
let mut t_486: Big;
let mut t_487: Big;
let mut t_488: u64;
let mut t_489: Arc<String>;
let mut t_490: Big;
let mut t_491: Big;
let mut t_492: Big;
let mut t_493: u64;
let mut t_494: Arc<String>;
let mut t_495: Arc<String>;
let mut t_496: Arc<Vec<u8>>;
let mut t_497: u8;
let mut r_806: Tstd_Option_ac72a09a;
let mut r_807: Tstd_Option_ac72a09a;
t_441 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_418(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_442 = Big::S(1i64);
t_443 = Big::S(36i64);
t_444 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_442.clone(), Big::S(0i64))) | (((__nm_blt(t_443.clone(), Big::S(0i64))) | (((__nm_blt(t_444.clone(), t_442.clone())) | (__nm_blt(__nm_bsub(t_444.clone(), t_442.clone()), t_443.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_445 = (((__nm_btos(t_442.clone())) as u64)).wrapping_add(((__nm_btos(t_443.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_442.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_445)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_446 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_442)) as u64), ((__nm_btos(t_443)) as u64));
t_447 = Big::S(0i64);
t_448 = Big::S(8i64);
t_449 = __nm_bofu(((__nm_sblen(&*{t_446.clone()})) as u128));
if (((__nm_blt(t_447.clone(), Big::S(0i64))) | (((__nm_blt(t_448.clone(), Big::S(0i64))) | (((__nm_blt(t_449.clone(), t_447.clone())) | (__nm_blt(__nm_bsub(t_449.clone(), t_447.clone()), t_448.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_450 = (((__nm_btos(t_447.clone())) as u64)).wrapping_add(((__nm_btos(t_448.clone())) as u64));
if ((((((__nm_sbound(&*{t_446.clone()}, ((__nm_btos(t_447.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_446.clone()}, t_450)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_451 = __nm_sslice(&*{t_446}, ((__nm_btos(t_447)) as u64), ((__nm_btos(t_448)) as u64));
t_452 = Big::S(1i64);
t_453 = Big::S(36i64);
t_454 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_452.clone(), Big::S(0i64))) | (((__nm_blt(t_453.clone(), Big::S(0i64))) | (((__nm_blt(t_454.clone(), t_452.clone())) | (__nm_blt(__nm_bsub(t_454.clone(), t_452.clone()), t_453.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_455 = (((__nm_btos(t_452.clone())) as u64)).wrapping_add(((__nm_btos(t_453.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_452.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_455)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_456 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_452)) as u64), ((__nm_btos(t_453)) as u64));
t_457 = Big::S(9i64);
t_458 = Big::S(4i64);
t_459 = __nm_bofu(((__nm_sblen(&*{t_456.clone()})) as u128));
if (((__nm_blt(t_457.clone(), Big::S(0i64))) | (((__nm_blt(t_458.clone(), Big::S(0i64))) | (((__nm_blt(t_459.clone(), t_457.clone())) | (__nm_blt(__nm_bsub(t_459.clone(), t_457.clone()), t_458.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_460 = (((__nm_btos(t_457.clone())) as u64)).wrapping_add(((__nm_btos(t_458.clone())) as u64));
if ((((((__nm_sbound(&*{t_456.clone()}, ((__nm_btos(t_457.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_456.clone()}, t_460)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_461 = __nm_sslice(&*{t_456}, ((__nm_btos(t_457)) as u64), ((__nm_btos(t_458)) as u64));
t_462 = __nm_cat(t_451, &*{t_461});
t_463 = Big::S(1i64);
t_464 = Big::S(36i64);
t_465 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_463.clone(), Big::S(0i64))) | (((__nm_blt(t_464.clone(), Big::S(0i64))) | (((__nm_blt(t_465.clone(), t_463.clone())) | (__nm_blt(__nm_bsub(t_465.clone(), t_463.clone()), t_464.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_466 = (((__nm_btos(t_463.clone())) as u64)).wrapping_add(((__nm_btos(t_464.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_463.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_466)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_467 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_463)) as u64), ((__nm_btos(t_464)) as u64));
t_468 = Big::S(14i64);
t_469 = Big::S(4i64);
t_470 = __nm_bofu(((__nm_sblen(&*{t_467.clone()})) as u128));
if (((__nm_blt(t_468.clone(), Big::S(0i64))) | (((__nm_blt(t_469.clone(), Big::S(0i64))) | (((__nm_blt(t_470.clone(), t_468.clone())) | (__nm_blt(__nm_bsub(t_470.clone(), t_468.clone()), t_469.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_471 = (((__nm_btos(t_468.clone())) as u64)).wrapping_add(((__nm_btos(t_469.clone())) as u64));
if ((((((__nm_sbound(&*{t_467.clone()}, ((__nm_btos(t_468.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_467.clone()}, t_471)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_472 = __nm_sslice(&*{t_467}, ((__nm_btos(t_468)) as u64), ((__nm_btos(t_469)) as u64));
t_473 = __nm_cat(t_462, &*{t_472});
t_474 = Big::S(1i64);
t_475 = Big::S(36i64);
t_476 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_474.clone(), Big::S(0i64))) | (((__nm_blt(t_475.clone(), Big::S(0i64))) | (((__nm_blt(t_476.clone(), t_474.clone())) | (__nm_blt(__nm_bsub(t_476.clone(), t_474.clone()), t_475.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_477 = (((__nm_btos(t_474.clone())) as u64)).wrapping_add(((__nm_btos(t_475.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_474.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_477)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_478 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_474)) as u64), ((__nm_btos(t_475)) as u64));
t_479 = Big::S(19i64);
t_480 = Big::S(4i64);
t_481 = __nm_bofu(((__nm_sblen(&*{t_478.clone()})) as u128));
if (((__nm_blt(t_479.clone(), Big::S(0i64))) | (((__nm_blt(t_480.clone(), Big::S(0i64))) | (((__nm_blt(t_481.clone(), t_479.clone())) | (__nm_blt(__nm_bsub(t_481.clone(), t_479.clone()), t_480.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_482 = (((__nm_btos(t_479.clone())) as u64)).wrapping_add(((__nm_btos(t_480.clone())) as u64));
if ((((((__nm_sbound(&*{t_478.clone()}, ((__nm_btos(t_479.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_478.clone()}, t_482)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_483 = __nm_sslice(&*{t_478}, ((__nm_btos(t_479)) as u64), ((__nm_btos(t_480)) as u64));
t_484 = __nm_cat(t_473, &*{t_483});
t_485 = Big::S(1i64);
t_486 = Big::S(36i64);
t_487 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_485.clone(), Big::S(0i64))) | (((__nm_blt(t_486.clone(), Big::S(0i64))) | (((__nm_blt(t_487.clone(), t_485.clone())) | (__nm_blt(__nm_bsub(t_487.clone(), t_485.clone()), t_486.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_488 = (((__nm_btos(t_485.clone())) as u64)).wrapping_add(((__nm_btos(t_486.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_485.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_488)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_489 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_485)) as u64), ((__nm_btos(t_486)) as u64));
t_490 = Big::S(24i64);
t_491 = Big::S(12i64);
t_492 = __nm_bofu(((__nm_sblen(&*{t_489.clone()})) as u128));
if (((__nm_blt(t_490.clone(), Big::S(0i64))) | (((__nm_blt(t_491.clone(), Big::S(0i64))) | (((__nm_blt(t_492.clone(), t_490.clone())) | (__nm_blt(__nm_bsub(t_492.clone(), t_490.clone()), t_491.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_493 = (((__nm_btos(t_490.clone())) as u64)).wrapping_add(((__nm_btos(t_491.clone())) as u64));
if ((((((__nm_sbound(&*{t_489.clone()}, ((__nm_btos(t_490.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_489.clone()}, t_493)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_494 = __nm_sslice(&*{t_489}, ((__nm_btos(t_490)) as u64), ((__nm_btos(t_491)) as u64));
t_495 = __nm_cat(t_484, &*{t_494});
t_496 = k_std_str_bytes_33c0a508(t_495);
t_497 = k_std_array_all_2c953a97_u(t_441, t_496);
if (t_497) != 0 {
r_806 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o13(t_11);
} else {
r_806 = __nm_ce976b50b3a22bcf2();
}
r_807 = r_806;
return r_807;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o13(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_498: Big;
let mut t_499: Big;
let mut t_500: Big;
let mut t_501: u64;
let mut t_502: Arc<String>;
let mut t_503: Big;
let mut t_504: Big;
let mut t_505: Big;
let mut t_506: u64;
let mut t_507: Arc<String>;
let mut t_508: Big;
let mut t_509: Big;
let mut t_510: Big;
let mut t_511: u64;
let mut t_512: Arc<String>;
let mut t_513: Big;
let mut t_514: Big;
let mut t_515: Big;
let mut t_516: u64;
let mut t_517: Arc<String>;
let mut t_518: Arc<String>;
let mut t_519: Big;
let mut t_520: Big;
let mut t_521: Big;
let mut t_522: u64;
let mut t_523: Arc<String>;
let mut t_524: Big;
let mut t_525: Big;
let mut t_526: Big;
let mut t_527: u64;
let mut t_528: Arc<String>;
let mut t_529: Arc<String>;
let mut t_530: Big;
let mut t_531: Big;
let mut t_532: Big;
let mut t_533: u64;
let mut t_534: Arc<String>;
let mut t_535: Big;
let mut t_536: Big;
let mut t_537: Big;
let mut t_538: u64;
let mut t_539: Arc<String>;
let mut t_540: Arc<String>;
let mut t_541: Big;
let mut t_542: Big;
let mut t_543: Big;
let mut t_544: u64;
let mut t_545: Arc<String>;
let mut t_546: Big;
let mut t_547: Big;
let mut t_548: Big;
let mut t_549: u64;
let mut t_550: Arc<String>;
let mut t_551: Arc<String>;
let mut t_552: Arc<String>;
let mut t_553: Big;
let mut t_554: Big;
let mut t_555: Big;
let mut t_556: u64;
let mut t_557: Arc<String>;
let mut t_558: Arc<String>;
let mut t_559: Big;
let mut t_560: Big;
let mut t_561: Big;
let mut t_562: u64;
let mut t_563: Arc<String>;
let mut t_564: Big;
let mut t_565: Big;
let mut t_566: Big;
let mut t_567: u64;
let mut t_568: Arc<String>;
let mut t_569: Big;
let mut t_570: Big;
let mut t_571: Big;
let mut t_572: u64;
let mut t_573: Arc<String>;
let mut t_574: Big;
let mut t_575: Big;
let mut t_576: Big;
let mut t_577: u64;
let mut t_578: Arc<String>;
let mut t_579: Arc<String>;
let mut t_580: Big;
let mut t_581: Big;
let mut t_582: Big;
let mut t_583: u64;
let mut t_584: Arc<String>;
let mut t_585: Big;
let mut t_586: Big;
let mut t_587: Big;
let mut t_588: u64;
let mut t_589: Arc<String>;
let mut t_590: Arc<String>;
let mut t_591: Big;
let mut t_592: Big;
let mut t_593: Big;
let mut t_594: u64;
let mut t_595: Arc<String>;
let mut t_596: Big;
let mut t_597: Big;
let mut t_598: Big;
let mut t_599: u64;
let mut t_600: Arc<String>;
let mut t_601: Arc<String>;
let mut t_602: Big;
let mut t_603: Big;
let mut t_604: Big;
let mut t_605: u64;
let mut t_606: Arc<String>;
let mut t_607: Big;
let mut t_608: Big;
let mut t_609: Big;
let mut t_610: u64;
let mut t_611: Arc<String>;
let mut t_612: Arc<String>;
let mut t_613: Arc<String>;
let mut t_614: Big;
let mut t_615: Big;
let mut t_616: Big;
let mut t_617: u64;
let mut t_618: Arc<String>;
let mut t_619: Arc<String>;
let mut t_620: Arc<String>;
let mut t_621: Big;
let mut t_622: Big;
let mut t_623: Big;
let mut t_624: u64;
let mut t_625: Arc<String>;
let mut t_626: Big;
let mut t_627: Big;
let mut t_628: Big;
let mut t_629: u64;
let mut t_630: Arc<String>;
let mut t_631: Big;
let mut t_632: Big;
let mut t_633: Big;
let mut t_634: u64;
let mut t_635: Arc<String>;
let mut t_636: Big;
let mut t_637: Big;
let mut t_638: Big;
let mut t_639: u64;
let mut t_640: Arc<String>;
let mut t_641: Arc<String>;
let mut t_642: Big;
let mut t_643: Big;
let mut t_644: Big;
let mut t_645: u64;
let mut t_646: Arc<String>;
let mut t_647: Big;
let mut t_648: Big;
let mut t_649: Big;
let mut t_650: u64;
let mut t_651: Arc<String>;
let mut t_652: Arc<String>;
let mut t_653: Big;
let mut t_654: Big;
let mut t_655: Big;
let mut t_656: u64;
let mut t_657: Arc<String>;
let mut t_658: Big;
let mut t_659: Big;
let mut t_660: Big;
let mut t_661: u64;
let mut t_662: Arc<String>;
let mut t_663: Arc<String>;
let mut t_664: Big;
let mut t_665: Big;
let mut t_666: Big;
let mut t_667: u64;
let mut t_668: Arc<String>;
let mut t_669: Big;
let mut t_670: Big;
let mut t_671: Big;
let mut t_672: u64;
let mut t_673: Arc<String>;
let mut t_674: Arc<String>;
let mut t_675: Arc<String>;
let mut t_676: Big;
let mut t_677: Big;
let mut t_678: Big;
let mut t_679: u64;
let mut t_680: Arc<String>;
let mut t_681: Arc<String>;
let mut t_682: Arc<String>;
let mut t_683: Big;
let mut t_684: Big;
let mut t_685: Big;
let mut t_686: u64;
let mut t_687: Arc<String>;
let mut t_688: Big;
let mut t_689: Big;
let mut t_690: Big;
let mut t_691: u64;
let mut t_692: Arc<String>;
let mut t_693: Big;
let mut t_694: Big;
let mut t_695: Big;
let mut t_696: u64;
let mut t_697: Arc<String>;
let mut t_698: Big;
let mut t_699: Big;
let mut t_700: Big;
let mut t_701: u64;
let mut t_702: Arc<String>;
let mut t_703: Arc<String>;
let mut t_704: Big;
let mut t_705: Big;
let mut t_706: Big;
let mut t_707: u64;
let mut t_708: Arc<String>;
let mut t_709: Big;
let mut t_710: Big;
let mut t_711: Big;
let mut t_712: u64;
let mut t_713: Arc<String>;
let mut t_714: Arc<String>;
let mut t_715: Big;
let mut t_716: Big;
let mut t_717: Big;
let mut t_718: u64;
let mut t_719: Arc<String>;
let mut t_720: Big;
let mut t_721: Big;
let mut t_722: Big;
let mut t_723: u64;
let mut t_724: Arc<String>;
let mut t_725: Arc<String>;
let mut t_726: Big;
let mut t_727: Big;
let mut t_728: Big;
let mut t_729: u64;
let mut t_730: Arc<String>;
let mut t_731: Big;
let mut t_732: Big;
let mut t_733: Big;
let mut t_734: u64;
let mut t_735: Arc<String>;
let mut t_736: Arc<String>;
let mut t_737: Arc<String>;
let mut t_738: Big;
let mut t_739: Big;
let mut t_740: Big;
let mut t_741: u64;
let mut t_742: Arc<String>;
let mut t_743: Arc<String>;
let mut t_744: Arc<String>;
let mut t_745: Big;
let mut t_746: Big;
let mut t_747: Big;
let mut t_748: u64;
let mut t_749: Arc<String>;
let mut t_750: Big;
let mut t_751: Big;
let mut t_752: Big;
let mut t_753: u64;
let mut t_754: Arc<String>;
let mut t_755: Big;
let mut t_756: Big;
let mut t_757: Big;
let mut t_758: u64;
let mut t_759: Arc<String>;
let mut t_760: Big;
let mut t_761: Big;
let mut t_762: Big;
let mut t_763: u64;
let mut t_764: Arc<String>;
let mut t_765: Arc<String>;
let mut t_766: Big;
let mut t_767: Big;
let mut t_768: Big;
let mut t_769: u64;
let mut t_770: Arc<String>;
let mut t_771: Big;
let mut t_772: Big;
let mut t_773: Big;
let mut t_774: u64;
let mut t_775: Arc<String>;
let mut t_776: Arc<String>;
let mut t_777: Big;
let mut t_778: Big;
let mut t_779: Big;
let mut t_780: u64;
let mut t_781: Arc<String>;
let mut t_782: Big;
let mut t_783: Big;
let mut t_784: Big;
let mut t_785: u64;
let mut t_786: Arc<String>;
let mut t_787: Arc<String>;
let mut t_788: Big;
let mut t_789: Big;
let mut t_790: Big;
let mut t_791: u64;
let mut t_792: Arc<String>;
let mut t_793: Big;
let mut t_794: Big;
let mut t_795: Big;
let mut t_796: u64;
let mut t_797: Arc<String>;
let mut t_798: Arc<String>;
let mut t_799: Arc<String>;
let mut t_800: Big;
let mut t_801: Big;
let mut t_802: Big;
let mut t_803: u64;
let mut t_804: Arc<String>;
let mut t_805: Arc<String>;
let mut r_806: Tstd_Option_ac72a09a;
t_498 = Big::S(1i64);
t_499 = Big::S(36i64);
t_500 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_498.clone(), Big::S(0i64))) | (((__nm_blt(t_499.clone(), Big::S(0i64))) | (((__nm_blt(t_500.clone(), t_498.clone())) | (__nm_blt(__nm_bsub(t_500.clone(), t_498.clone()), t_499.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_501 = (((__nm_btos(t_498.clone())) as u64)).wrapping_add(((__nm_btos(t_499.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_498.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_501)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_502 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_498)) as u64), ((__nm_btos(t_499)) as u64));
t_503 = Big::S(0i64);
t_504 = Big::S(8i64);
t_505 = __nm_bofu(((__nm_sblen(&*{t_502.clone()})) as u128));
if (((__nm_blt(t_503.clone(), Big::S(0i64))) | (((__nm_blt(t_504.clone(), Big::S(0i64))) | (((__nm_blt(t_505.clone(), t_503.clone())) | (__nm_blt(__nm_bsub(t_505.clone(), t_503.clone()), t_504.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_506 = (((__nm_btos(t_503.clone())) as u64)).wrapping_add(((__nm_btos(t_504.clone())) as u64));
if ((((((__nm_sbound(&*{t_502.clone()}, ((__nm_btos(t_503.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_502.clone()}, t_506)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_507 = __nm_sslice(&*{t_502}, ((__nm_btos(t_503)) as u64), ((__nm_btos(t_504)) as u64));
t_508 = Big::S(1i64);
t_509 = Big::S(36i64);
t_510 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_508.clone(), Big::S(0i64))) | (((__nm_blt(t_509.clone(), Big::S(0i64))) | (((__nm_blt(t_510.clone(), t_508.clone())) | (__nm_blt(__nm_bsub(t_510.clone(), t_508.clone()), t_509.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_511 = (((__nm_btos(t_508.clone())) as u64)).wrapping_add(((__nm_btos(t_509.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_508.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_511)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_512 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_508)) as u64), ((__nm_btos(t_509)) as u64));
t_513 = Big::S(9i64);
t_514 = Big::S(4i64);
t_515 = __nm_bofu(((__nm_sblen(&*{t_512.clone()})) as u128));
if (((__nm_blt(t_513.clone(), Big::S(0i64))) | (((__nm_blt(t_514.clone(), Big::S(0i64))) | (((__nm_blt(t_515.clone(), t_513.clone())) | (__nm_blt(__nm_bsub(t_515.clone(), t_513.clone()), t_514.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_516 = (((__nm_btos(t_513.clone())) as u64)).wrapping_add(((__nm_btos(t_514.clone())) as u64));
if ((((((__nm_sbound(&*{t_512.clone()}, ((__nm_btos(t_513.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_512.clone()}, t_516)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_517 = __nm_sslice(&*{t_512}, ((__nm_btos(t_513)) as u64), ((__nm_btos(t_514)) as u64));
t_518 = __nm_cat(t_507, &*{t_517});
t_519 = Big::S(1i64);
t_520 = Big::S(36i64);
t_521 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_519.clone(), Big::S(0i64))) | (((__nm_blt(t_520.clone(), Big::S(0i64))) | (((__nm_blt(t_521.clone(), t_519.clone())) | (__nm_blt(__nm_bsub(t_521.clone(), t_519.clone()), t_520.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_522 = (((__nm_btos(t_519.clone())) as u64)).wrapping_add(((__nm_btos(t_520.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_519.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_522)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_523 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_519)) as u64), ((__nm_btos(t_520)) as u64));
t_524 = Big::S(14i64);
t_525 = Big::S(4i64);
t_526 = __nm_bofu(((__nm_sblen(&*{t_523.clone()})) as u128));
if (((__nm_blt(t_524.clone(), Big::S(0i64))) | (((__nm_blt(t_525.clone(), Big::S(0i64))) | (((__nm_blt(t_526.clone(), t_524.clone())) | (__nm_blt(__nm_bsub(t_526.clone(), t_524.clone()), t_525.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_527 = (((__nm_btos(t_524.clone())) as u64)).wrapping_add(((__nm_btos(t_525.clone())) as u64));
if ((((((__nm_sbound(&*{t_523.clone()}, ((__nm_btos(t_524.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_523.clone()}, t_527)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_528 = __nm_sslice(&*{t_523}, ((__nm_btos(t_524)) as u64), ((__nm_btos(t_525)) as u64));
t_529 = __nm_cat(t_518, &*{t_528});
t_530 = Big::S(1i64);
t_531 = Big::S(36i64);
t_532 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_530.clone(), Big::S(0i64))) | (((__nm_blt(t_531.clone(), Big::S(0i64))) | (((__nm_blt(t_532.clone(), t_530.clone())) | (__nm_blt(__nm_bsub(t_532.clone(), t_530.clone()), t_531.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_533 = (((__nm_btos(t_530.clone())) as u64)).wrapping_add(((__nm_btos(t_531.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_530.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_533)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_534 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_530)) as u64), ((__nm_btos(t_531)) as u64));
t_535 = Big::S(19i64);
t_536 = Big::S(4i64);
t_537 = __nm_bofu(((__nm_sblen(&*{t_534.clone()})) as u128));
if (((__nm_blt(t_535.clone(), Big::S(0i64))) | (((__nm_blt(t_536.clone(), Big::S(0i64))) | (((__nm_blt(t_537.clone(), t_535.clone())) | (__nm_blt(__nm_bsub(t_537.clone(), t_535.clone()), t_536.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_538 = (((__nm_btos(t_535.clone())) as u64)).wrapping_add(((__nm_btos(t_536.clone())) as u64));
if ((((((__nm_sbound(&*{t_534.clone()}, ((__nm_btos(t_535.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_534.clone()}, t_538)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_539 = __nm_sslice(&*{t_534}, ((__nm_btos(t_535)) as u64), ((__nm_btos(t_536)) as u64));
t_540 = __nm_cat(t_529, &*{t_539});
t_541 = Big::S(1i64);
t_542 = Big::S(36i64);
t_543 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_541.clone(), Big::S(0i64))) | (((__nm_blt(t_542.clone(), Big::S(0i64))) | (((__nm_blt(t_543.clone(), t_541.clone())) | (__nm_blt(__nm_bsub(t_543.clone(), t_541.clone()), t_542.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_544 = (((__nm_btos(t_541.clone())) as u64)).wrapping_add(((__nm_btos(t_542.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_541.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_544)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_545 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_541)) as u64), ((__nm_btos(t_542)) as u64));
t_546 = Big::S(24i64);
t_547 = Big::S(12i64);
t_548 = __nm_bofu(((__nm_sblen(&*{t_545.clone()})) as u128));
if (((__nm_blt(t_546.clone(), Big::S(0i64))) | (((__nm_blt(t_547.clone(), Big::S(0i64))) | (((__nm_blt(t_548.clone(), t_546.clone())) | (__nm_blt(__nm_bsub(t_548.clone(), t_546.clone()), t_547.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_549 = (((__nm_btos(t_546.clone())) as u64)).wrapping_add(((__nm_btos(t_547.clone())) as u64));
if ((((((__nm_sbound(&*{t_545.clone()}, ((__nm_btos(t_546.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_545.clone()}, t_549)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_550 = __nm_sslice(&*{t_545}, ((__nm_btos(t_546)) as u64), ((__nm_btos(t_547)) as u64));
t_551 = __nm_cat(t_540, &*{t_550});
t_552 = k_std_str_lower_ascii_e68674d5(t_551);
t_553 = Big::S(0i64);
t_554 = Big::S(8i64);
t_555 = __nm_bofu(((__nm_sblen(&*{t_552.clone()})) as u128));
if (((__nm_blt(t_553.clone(), Big::S(0i64))) | (((__nm_blt(t_554.clone(), Big::S(0i64))) | (((__nm_blt(t_555.clone(), t_553.clone())) | (__nm_blt(__nm_bsub(t_555.clone(), t_553.clone()), t_554.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_556 = (((__nm_btos(t_553.clone())) as u64)).wrapping_add(((__nm_btos(t_554.clone())) as u64));
if ((((((__nm_sbound(&*{t_552.clone()}, ((__nm_btos(t_553.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_552.clone()}, t_556)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_557 = __nm_sslice(&*{t_552}, ((__nm_btos(t_553)) as u64), ((__nm_btos(t_554)) as u64));
t_558 = __nm_cat(t_557, &*{"-"});
t_559 = Big::S(1i64);
t_560 = Big::S(36i64);
t_561 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_559.clone(), Big::S(0i64))) | (((__nm_blt(t_560.clone(), Big::S(0i64))) | (((__nm_blt(t_561.clone(), t_559.clone())) | (__nm_blt(__nm_bsub(t_561.clone(), t_559.clone()), t_560.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_562 = (((__nm_btos(t_559.clone())) as u64)).wrapping_add(((__nm_btos(t_560.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_559.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_562)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_563 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_559)) as u64), ((__nm_btos(t_560)) as u64));
t_564 = Big::S(0i64);
t_565 = Big::S(8i64);
t_566 = __nm_bofu(((__nm_sblen(&*{t_563.clone()})) as u128));
if (((__nm_blt(t_564.clone(), Big::S(0i64))) | (((__nm_blt(t_565.clone(), Big::S(0i64))) | (((__nm_blt(t_566.clone(), t_564.clone())) | (__nm_blt(__nm_bsub(t_566.clone(), t_564.clone()), t_565.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_567 = (((__nm_btos(t_564.clone())) as u64)).wrapping_add(((__nm_btos(t_565.clone())) as u64));
if ((((((__nm_sbound(&*{t_563.clone()}, ((__nm_btos(t_564.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_563.clone()}, t_567)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_568 = __nm_sslice(&*{t_563}, ((__nm_btos(t_564)) as u64), ((__nm_btos(t_565)) as u64));
t_569 = Big::S(1i64);
t_570 = Big::S(36i64);
t_571 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_569.clone(), Big::S(0i64))) | (((__nm_blt(t_570.clone(), Big::S(0i64))) | (((__nm_blt(t_571.clone(), t_569.clone())) | (__nm_blt(__nm_bsub(t_571.clone(), t_569.clone()), t_570.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_572 = (((__nm_btos(t_569.clone())) as u64)).wrapping_add(((__nm_btos(t_570.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_569.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_572)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_573 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_569)) as u64), ((__nm_btos(t_570)) as u64));
t_574 = Big::S(9i64);
t_575 = Big::S(4i64);
t_576 = __nm_bofu(((__nm_sblen(&*{t_573.clone()})) as u128));
if (((__nm_blt(t_574.clone(), Big::S(0i64))) | (((__nm_blt(t_575.clone(), Big::S(0i64))) | (((__nm_blt(t_576.clone(), t_574.clone())) | (__nm_blt(__nm_bsub(t_576.clone(), t_574.clone()), t_575.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_577 = (((__nm_btos(t_574.clone())) as u64)).wrapping_add(((__nm_btos(t_575.clone())) as u64));
if ((((((__nm_sbound(&*{t_573.clone()}, ((__nm_btos(t_574.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_573.clone()}, t_577)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_578 = __nm_sslice(&*{t_573}, ((__nm_btos(t_574)) as u64), ((__nm_btos(t_575)) as u64));
t_579 = __nm_cat(t_568, &*{t_578});
t_580 = Big::S(1i64);
t_581 = Big::S(36i64);
t_582 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_580.clone(), Big::S(0i64))) | (((__nm_blt(t_581.clone(), Big::S(0i64))) | (((__nm_blt(t_582.clone(), t_580.clone())) | (__nm_blt(__nm_bsub(t_582.clone(), t_580.clone()), t_581.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_583 = (((__nm_btos(t_580.clone())) as u64)).wrapping_add(((__nm_btos(t_581.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_580.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_583)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_584 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_580)) as u64), ((__nm_btos(t_581)) as u64));
t_585 = Big::S(14i64);
t_586 = Big::S(4i64);
t_587 = __nm_bofu(((__nm_sblen(&*{t_584.clone()})) as u128));
if (((__nm_blt(t_585.clone(), Big::S(0i64))) | (((__nm_blt(t_586.clone(), Big::S(0i64))) | (((__nm_blt(t_587.clone(), t_585.clone())) | (__nm_blt(__nm_bsub(t_587.clone(), t_585.clone()), t_586.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_588 = (((__nm_btos(t_585.clone())) as u64)).wrapping_add(((__nm_btos(t_586.clone())) as u64));
if ((((((__nm_sbound(&*{t_584.clone()}, ((__nm_btos(t_585.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_584.clone()}, t_588)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_589 = __nm_sslice(&*{t_584}, ((__nm_btos(t_585)) as u64), ((__nm_btos(t_586)) as u64));
t_590 = __nm_cat(t_579, &*{t_589});
t_591 = Big::S(1i64);
t_592 = Big::S(36i64);
t_593 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_591.clone(), Big::S(0i64))) | (((__nm_blt(t_592.clone(), Big::S(0i64))) | (((__nm_blt(t_593.clone(), t_591.clone())) | (__nm_blt(__nm_bsub(t_593.clone(), t_591.clone()), t_592.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_594 = (((__nm_btos(t_591.clone())) as u64)).wrapping_add(((__nm_btos(t_592.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_591.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_594)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_595 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_591)) as u64), ((__nm_btos(t_592)) as u64));
t_596 = Big::S(19i64);
t_597 = Big::S(4i64);
t_598 = __nm_bofu(((__nm_sblen(&*{t_595.clone()})) as u128));
if (((__nm_blt(t_596.clone(), Big::S(0i64))) | (((__nm_blt(t_597.clone(), Big::S(0i64))) | (((__nm_blt(t_598.clone(), t_596.clone())) | (__nm_blt(__nm_bsub(t_598.clone(), t_596.clone()), t_597.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_599 = (((__nm_btos(t_596.clone())) as u64)).wrapping_add(((__nm_btos(t_597.clone())) as u64));
if ((((((__nm_sbound(&*{t_595.clone()}, ((__nm_btos(t_596.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_595.clone()}, t_599)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_600 = __nm_sslice(&*{t_595}, ((__nm_btos(t_596)) as u64), ((__nm_btos(t_597)) as u64));
t_601 = __nm_cat(t_590, &*{t_600});
t_602 = Big::S(1i64);
t_603 = Big::S(36i64);
t_604 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_602.clone(), Big::S(0i64))) | (((__nm_blt(t_603.clone(), Big::S(0i64))) | (((__nm_blt(t_604.clone(), t_602.clone())) | (__nm_blt(__nm_bsub(t_604.clone(), t_602.clone()), t_603.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_605 = (((__nm_btos(t_602.clone())) as u64)).wrapping_add(((__nm_btos(t_603.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_602.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_605)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_606 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_602)) as u64), ((__nm_btos(t_603)) as u64));
t_607 = Big::S(24i64);
t_608 = Big::S(12i64);
t_609 = __nm_bofu(((__nm_sblen(&*{t_606.clone()})) as u128));
if (((__nm_blt(t_607.clone(), Big::S(0i64))) | (((__nm_blt(t_608.clone(), Big::S(0i64))) | (((__nm_blt(t_609.clone(), t_607.clone())) | (__nm_blt(__nm_bsub(t_609.clone(), t_607.clone()), t_608.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_610 = (((__nm_btos(t_607.clone())) as u64)).wrapping_add(((__nm_btos(t_608.clone())) as u64));
if ((((((__nm_sbound(&*{t_606.clone()}, ((__nm_btos(t_607.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_606.clone()}, t_610)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_611 = __nm_sslice(&*{t_606}, ((__nm_btos(t_607)) as u64), ((__nm_btos(t_608)) as u64));
t_612 = __nm_cat(t_601, &*{t_611});
t_613 = k_std_str_lower_ascii_e68674d5(t_612);
t_614 = Big::S(8i64);
t_615 = Big::S(4i64);
t_616 = __nm_bofu(((__nm_sblen(&*{t_613.clone()})) as u128));
if (((__nm_blt(t_614.clone(), Big::S(0i64))) | (((__nm_blt(t_615.clone(), Big::S(0i64))) | (((__nm_blt(t_616.clone(), t_614.clone())) | (__nm_blt(__nm_bsub(t_616.clone(), t_614.clone()), t_615.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_617 = (((__nm_btos(t_614.clone())) as u64)).wrapping_add(((__nm_btos(t_615.clone())) as u64));
if ((((((__nm_sbound(&*{t_613.clone()}, ((__nm_btos(t_614.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_613.clone()}, t_617)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_618 = __nm_sslice(&*{t_613}, ((__nm_btos(t_614)) as u64), ((__nm_btos(t_615)) as u64));
t_619 = __nm_cat(t_558, &*{t_618});
t_620 = __nm_cat(t_619, &*{"-"});
t_621 = Big::S(1i64);
t_622 = Big::S(36i64);
t_623 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_621.clone(), Big::S(0i64))) | (((__nm_blt(t_622.clone(), Big::S(0i64))) | (((__nm_blt(t_623.clone(), t_621.clone())) | (__nm_blt(__nm_bsub(t_623.clone(), t_621.clone()), t_622.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_624 = (((__nm_btos(t_621.clone())) as u64)).wrapping_add(((__nm_btos(t_622.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_621.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_624)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_625 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_621)) as u64), ((__nm_btos(t_622)) as u64));
t_626 = Big::S(0i64);
t_627 = Big::S(8i64);
t_628 = __nm_bofu(((__nm_sblen(&*{t_625.clone()})) as u128));
if (((__nm_blt(t_626.clone(), Big::S(0i64))) | (((__nm_blt(t_627.clone(), Big::S(0i64))) | (((__nm_blt(t_628.clone(), t_626.clone())) | (__nm_blt(__nm_bsub(t_628.clone(), t_626.clone()), t_627.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_629 = (((__nm_btos(t_626.clone())) as u64)).wrapping_add(((__nm_btos(t_627.clone())) as u64));
if ((((((__nm_sbound(&*{t_625.clone()}, ((__nm_btos(t_626.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_625.clone()}, t_629)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_630 = __nm_sslice(&*{t_625}, ((__nm_btos(t_626)) as u64), ((__nm_btos(t_627)) as u64));
t_631 = Big::S(1i64);
t_632 = Big::S(36i64);
t_633 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_631.clone(), Big::S(0i64))) | (((__nm_blt(t_632.clone(), Big::S(0i64))) | (((__nm_blt(t_633.clone(), t_631.clone())) | (__nm_blt(__nm_bsub(t_633.clone(), t_631.clone()), t_632.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_634 = (((__nm_btos(t_631.clone())) as u64)).wrapping_add(((__nm_btos(t_632.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_631.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_634)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_635 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_631)) as u64), ((__nm_btos(t_632)) as u64));
t_636 = Big::S(9i64);
t_637 = Big::S(4i64);
t_638 = __nm_bofu(((__nm_sblen(&*{t_635.clone()})) as u128));
if (((__nm_blt(t_636.clone(), Big::S(0i64))) | (((__nm_blt(t_637.clone(), Big::S(0i64))) | (((__nm_blt(t_638.clone(), t_636.clone())) | (__nm_blt(__nm_bsub(t_638.clone(), t_636.clone()), t_637.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_639 = (((__nm_btos(t_636.clone())) as u64)).wrapping_add(((__nm_btos(t_637.clone())) as u64));
if ((((((__nm_sbound(&*{t_635.clone()}, ((__nm_btos(t_636.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_635.clone()}, t_639)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_640 = __nm_sslice(&*{t_635}, ((__nm_btos(t_636)) as u64), ((__nm_btos(t_637)) as u64));
t_641 = __nm_cat(t_630, &*{t_640});
t_642 = Big::S(1i64);
t_643 = Big::S(36i64);
t_644 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_642.clone(), Big::S(0i64))) | (((__nm_blt(t_643.clone(), Big::S(0i64))) | (((__nm_blt(t_644.clone(), t_642.clone())) | (__nm_blt(__nm_bsub(t_644.clone(), t_642.clone()), t_643.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_645 = (((__nm_btos(t_642.clone())) as u64)).wrapping_add(((__nm_btos(t_643.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_642.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_645)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_646 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_642)) as u64), ((__nm_btos(t_643)) as u64));
t_647 = Big::S(14i64);
t_648 = Big::S(4i64);
t_649 = __nm_bofu(((__nm_sblen(&*{t_646.clone()})) as u128));
if (((__nm_blt(t_647.clone(), Big::S(0i64))) | (((__nm_blt(t_648.clone(), Big::S(0i64))) | (((__nm_blt(t_649.clone(), t_647.clone())) | (__nm_blt(__nm_bsub(t_649.clone(), t_647.clone()), t_648.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_650 = (((__nm_btos(t_647.clone())) as u64)).wrapping_add(((__nm_btos(t_648.clone())) as u64));
if ((((((__nm_sbound(&*{t_646.clone()}, ((__nm_btos(t_647.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_646.clone()}, t_650)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_651 = __nm_sslice(&*{t_646}, ((__nm_btos(t_647)) as u64), ((__nm_btos(t_648)) as u64));
t_652 = __nm_cat(t_641, &*{t_651});
t_653 = Big::S(1i64);
t_654 = Big::S(36i64);
t_655 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_653.clone(), Big::S(0i64))) | (((__nm_blt(t_654.clone(), Big::S(0i64))) | (((__nm_blt(t_655.clone(), t_653.clone())) | (__nm_blt(__nm_bsub(t_655.clone(), t_653.clone()), t_654.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_656 = (((__nm_btos(t_653.clone())) as u64)).wrapping_add(((__nm_btos(t_654.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_653.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_656)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_657 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_653)) as u64), ((__nm_btos(t_654)) as u64));
t_658 = Big::S(19i64);
t_659 = Big::S(4i64);
t_660 = __nm_bofu(((__nm_sblen(&*{t_657.clone()})) as u128));
if (((__nm_blt(t_658.clone(), Big::S(0i64))) | (((__nm_blt(t_659.clone(), Big::S(0i64))) | (((__nm_blt(t_660.clone(), t_658.clone())) | (__nm_blt(__nm_bsub(t_660.clone(), t_658.clone()), t_659.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_661 = (((__nm_btos(t_658.clone())) as u64)).wrapping_add(((__nm_btos(t_659.clone())) as u64));
if ((((((__nm_sbound(&*{t_657.clone()}, ((__nm_btos(t_658.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_657.clone()}, t_661)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_662 = __nm_sslice(&*{t_657}, ((__nm_btos(t_658)) as u64), ((__nm_btos(t_659)) as u64));
t_663 = __nm_cat(t_652, &*{t_662});
t_664 = Big::S(1i64);
t_665 = Big::S(36i64);
t_666 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_664.clone(), Big::S(0i64))) | (((__nm_blt(t_665.clone(), Big::S(0i64))) | (((__nm_blt(t_666.clone(), t_664.clone())) | (__nm_blt(__nm_bsub(t_666.clone(), t_664.clone()), t_665.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_667 = (((__nm_btos(t_664.clone())) as u64)).wrapping_add(((__nm_btos(t_665.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_664.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_667)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_668 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_664)) as u64), ((__nm_btos(t_665)) as u64));
t_669 = Big::S(24i64);
t_670 = Big::S(12i64);
t_671 = __nm_bofu(((__nm_sblen(&*{t_668.clone()})) as u128));
if (((__nm_blt(t_669.clone(), Big::S(0i64))) | (((__nm_blt(t_670.clone(), Big::S(0i64))) | (((__nm_blt(t_671.clone(), t_669.clone())) | (__nm_blt(__nm_bsub(t_671.clone(), t_669.clone()), t_670.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_672 = (((__nm_btos(t_669.clone())) as u64)).wrapping_add(((__nm_btos(t_670.clone())) as u64));
if ((((((__nm_sbound(&*{t_668.clone()}, ((__nm_btos(t_669.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_668.clone()}, t_672)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_673 = __nm_sslice(&*{t_668}, ((__nm_btos(t_669)) as u64), ((__nm_btos(t_670)) as u64));
t_674 = __nm_cat(t_663, &*{t_673});
t_675 = k_std_str_lower_ascii_e68674d5(t_674);
t_676 = Big::S(12i64);
t_677 = Big::S(4i64);
t_678 = __nm_bofu(((__nm_sblen(&*{t_675.clone()})) as u128));
if (((__nm_blt(t_676.clone(), Big::S(0i64))) | (((__nm_blt(t_677.clone(), Big::S(0i64))) | (((__nm_blt(t_678.clone(), t_676.clone())) | (__nm_blt(__nm_bsub(t_678.clone(), t_676.clone()), t_677.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_679 = (((__nm_btos(t_676.clone())) as u64)).wrapping_add(((__nm_btos(t_677.clone())) as u64));
if ((((((__nm_sbound(&*{t_675.clone()}, ((__nm_btos(t_676.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_675.clone()}, t_679)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_680 = __nm_sslice(&*{t_675}, ((__nm_btos(t_676)) as u64), ((__nm_btos(t_677)) as u64));
t_681 = __nm_cat(t_620, &*{t_680});
t_682 = __nm_cat(t_681, &*{"-"});
t_683 = Big::S(1i64);
t_684 = Big::S(36i64);
t_685 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_683.clone(), Big::S(0i64))) | (((__nm_blt(t_684.clone(), Big::S(0i64))) | (((__nm_blt(t_685.clone(), t_683.clone())) | (__nm_blt(__nm_bsub(t_685.clone(), t_683.clone()), t_684.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_686 = (((__nm_btos(t_683.clone())) as u64)).wrapping_add(((__nm_btos(t_684.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_683.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_686)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_687 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_683)) as u64), ((__nm_btos(t_684)) as u64));
t_688 = Big::S(0i64);
t_689 = Big::S(8i64);
t_690 = __nm_bofu(((__nm_sblen(&*{t_687.clone()})) as u128));
if (((__nm_blt(t_688.clone(), Big::S(0i64))) | (((__nm_blt(t_689.clone(), Big::S(0i64))) | (((__nm_blt(t_690.clone(), t_688.clone())) | (__nm_blt(__nm_bsub(t_690.clone(), t_688.clone()), t_689.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_691 = (((__nm_btos(t_688.clone())) as u64)).wrapping_add(((__nm_btos(t_689.clone())) as u64));
if ((((((__nm_sbound(&*{t_687.clone()}, ((__nm_btos(t_688.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_687.clone()}, t_691)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_692 = __nm_sslice(&*{t_687}, ((__nm_btos(t_688)) as u64), ((__nm_btos(t_689)) as u64));
t_693 = Big::S(1i64);
t_694 = Big::S(36i64);
t_695 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_693.clone(), Big::S(0i64))) | (((__nm_blt(t_694.clone(), Big::S(0i64))) | (((__nm_blt(t_695.clone(), t_693.clone())) | (__nm_blt(__nm_bsub(t_695.clone(), t_693.clone()), t_694.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_696 = (((__nm_btos(t_693.clone())) as u64)).wrapping_add(((__nm_btos(t_694.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_693.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_696)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_697 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_693)) as u64), ((__nm_btos(t_694)) as u64));
t_698 = Big::S(9i64);
t_699 = Big::S(4i64);
t_700 = __nm_bofu(((__nm_sblen(&*{t_697.clone()})) as u128));
if (((__nm_blt(t_698.clone(), Big::S(0i64))) | (((__nm_blt(t_699.clone(), Big::S(0i64))) | (((__nm_blt(t_700.clone(), t_698.clone())) | (__nm_blt(__nm_bsub(t_700.clone(), t_698.clone()), t_699.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_701 = (((__nm_btos(t_698.clone())) as u64)).wrapping_add(((__nm_btos(t_699.clone())) as u64));
if ((((((__nm_sbound(&*{t_697.clone()}, ((__nm_btos(t_698.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_697.clone()}, t_701)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_702 = __nm_sslice(&*{t_697}, ((__nm_btos(t_698)) as u64), ((__nm_btos(t_699)) as u64));
t_703 = __nm_cat(t_692, &*{t_702});
t_704 = Big::S(1i64);
t_705 = Big::S(36i64);
t_706 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_704.clone(), Big::S(0i64))) | (((__nm_blt(t_705.clone(), Big::S(0i64))) | (((__nm_blt(t_706.clone(), t_704.clone())) | (__nm_blt(__nm_bsub(t_706.clone(), t_704.clone()), t_705.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_707 = (((__nm_btos(t_704.clone())) as u64)).wrapping_add(((__nm_btos(t_705.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_704.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_707)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_708 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_704)) as u64), ((__nm_btos(t_705)) as u64));
t_709 = Big::S(14i64);
t_710 = Big::S(4i64);
t_711 = __nm_bofu(((__nm_sblen(&*{t_708.clone()})) as u128));
if (((__nm_blt(t_709.clone(), Big::S(0i64))) | (((__nm_blt(t_710.clone(), Big::S(0i64))) | (((__nm_blt(t_711.clone(), t_709.clone())) | (__nm_blt(__nm_bsub(t_711.clone(), t_709.clone()), t_710.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_712 = (((__nm_btos(t_709.clone())) as u64)).wrapping_add(((__nm_btos(t_710.clone())) as u64));
if ((((((__nm_sbound(&*{t_708.clone()}, ((__nm_btos(t_709.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_708.clone()}, t_712)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_713 = __nm_sslice(&*{t_708}, ((__nm_btos(t_709)) as u64), ((__nm_btos(t_710)) as u64));
t_714 = __nm_cat(t_703, &*{t_713});
t_715 = Big::S(1i64);
t_716 = Big::S(36i64);
t_717 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_715.clone(), Big::S(0i64))) | (((__nm_blt(t_716.clone(), Big::S(0i64))) | (((__nm_blt(t_717.clone(), t_715.clone())) | (__nm_blt(__nm_bsub(t_717.clone(), t_715.clone()), t_716.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_718 = (((__nm_btos(t_715.clone())) as u64)).wrapping_add(((__nm_btos(t_716.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_715.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_718)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_719 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_715)) as u64), ((__nm_btos(t_716)) as u64));
t_720 = Big::S(19i64);
t_721 = Big::S(4i64);
t_722 = __nm_bofu(((__nm_sblen(&*{t_719.clone()})) as u128));
if (((__nm_blt(t_720.clone(), Big::S(0i64))) | (((__nm_blt(t_721.clone(), Big::S(0i64))) | (((__nm_blt(t_722.clone(), t_720.clone())) | (__nm_blt(__nm_bsub(t_722.clone(), t_720.clone()), t_721.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_723 = (((__nm_btos(t_720.clone())) as u64)).wrapping_add(((__nm_btos(t_721.clone())) as u64));
if ((((((__nm_sbound(&*{t_719.clone()}, ((__nm_btos(t_720.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_719.clone()}, t_723)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_724 = __nm_sslice(&*{t_719}, ((__nm_btos(t_720)) as u64), ((__nm_btos(t_721)) as u64));
t_725 = __nm_cat(t_714, &*{t_724});
t_726 = Big::S(1i64);
t_727 = Big::S(36i64);
t_728 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_726.clone(), Big::S(0i64))) | (((__nm_blt(t_727.clone(), Big::S(0i64))) | (((__nm_blt(t_728.clone(), t_726.clone())) | (__nm_blt(__nm_bsub(t_728.clone(), t_726.clone()), t_727.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_729 = (((__nm_btos(t_726.clone())) as u64)).wrapping_add(((__nm_btos(t_727.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_726.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_729)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_730 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_726)) as u64), ((__nm_btos(t_727)) as u64));
t_731 = Big::S(24i64);
t_732 = Big::S(12i64);
t_733 = __nm_bofu(((__nm_sblen(&*{t_730.clone()})) as u128));
if (((__nm_blt(t_731.clone(), Big::S(0i64))) | (((__nm_blt(t_732.clone(), Big::S(0i64))) | (((__nm_blt(t_733.clone(), t_731.clone())) | (__nm_blt(__nm_bsub(t_733.clone(), t_731.clone()), t_732.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_734 = (((__nm_btos(t_731.clone())) as u64)).wrapping_add(((__nm_btos(t_732.clone())) as u64));
if ((((((__nm_sbound(&*{t_730.clone()}, ((__nm_btos(t_731.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_730.clone()}, t_734)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_735 = __nm_sslice(&*{t_730}, ((__nm_btos(t_731)) as u64), ((__nm_btos(t_732)) as u64));
t_736 = __nm_cat(t_725, &*{t_735});
t_737 = k_std_str_lower_ascii_e68674d5(t_736);
t_738 = Big::S(16i64);
t_739 = Big::S(4i64);
t_740 = __nm_bofu(((__nm_sblen(&*{t_737.clone()})) as u128));
if (((__nm_blt(t_738.clone(), Big::S(0i64))) | (((__nm_blt(t_739.clone(), Big::S(0i64))) | (((__nm_blt(t_740.clone(), t_738.clone())) | (__nm_blt(__nm_bsub(t_740.clone(), t_738.clone()), t_739.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_741 = (((__nm_btos(t_738.clone())) as u64)).wrapping_add(((__nm_btos(t_739.clone())) as u64));
if ((((((__nm_sbound(&*{t_737.clone()}, ((__nm_btos(t_738.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_737.clone()}, t_741)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_742 = __nm_sslice(&*{t_737}, ((__nm_btos(t_738)) as u64), ((__nm_btos(t_739)) as u64));
t_743 = __nm_cat(t_682, &*{t_742});
t_744 = __nm_cat(t_743, &*{"-"});
t_745 = Big::S(1i64);
t_746 = Big::S(36i64);
t_747 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_745.clone(), Big::S(0i64))) | (((__nm_blt(t_746.clone(), Big::S(0i64))) | (((__nm_blt(t_747.clone(), t_745.clone())) | (__nm_blt(__nm_bsub(t_747.clone(), t_745.clone()), t_746.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_748 = (((__nm_btos(t_745.clone())) as u64)).wrapping_add(((__nm_btos(t_746.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_745.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_748)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_749 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_745)) as u64), ((__nm_btos(t_746)) as u64));
t_750 = Big::S(0i64);
t_751 = Big::S(8i64);
t_752 = __nm_bofu(((__nm_sblen(&*{t_749.clone()})) as u128));
if (((__nm_blt(t_750.clone(), Big::S(0i64))) | (((__nm_blt(t_751.clone(), Big::S(0i64))) | (((__nm_blt(t_752.clone(), t_750.clone())) | (__nm_blt(__nm_bsub(t_752.clone(), t_750.clone()), t_751.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_753 = (((__nm_btos(t_750.clone())) as u64)).wrapping_add(((__nm_btos(t_751.clone())) as u64));
if ((((((__nm_sbound(&*{t_749.clone()}, ((__nm_btos(t_750.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_749.clone()}, t_753)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_754 = __nm_sslice(&*{t_749}, ((__nm_btos(t_750)) as u64), ((__nm_btos(t_751)) as u64));
t_755 = Big::S(1i64);
t_756 = Big::S(36i64);
t_757 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_755.clone(), Big::S(0i64))) | (((__nm_blt(t_756.clone(), Big::S(0i64))) | (((__nm_blt(t_757.clone(), t_755.clone())) | (__nm_blt(__nm_bsub(t_757.clone(), t_755.clone()), t_756.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_758 = (((__nm_btos(t_755.clone())) as u64)).wrapping_add(((__nm_btos(t_756.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_755.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_758)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_759 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_755)) as u64), ((__nm_btos(t_756)) as u64));
t_760 = Big::S(9i64);
t_761 = Big::S(4i64);
t_762 = __nm_bofu(((__nm_sblen(&*{t_759.clone()})) as u128));
if (((__nm_blt(t_760.clone(), Big::S(0i64))) | (((__nm_blt(t_761.clone(), Big::S(0i64))) | (((__nm_blt(t_762.clone(), t_760.clone())) | (__nm_blt(__nm_bsub(t_762.clone(), t_760.clone()), t_761.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_763 = (((__nm_btos(t_760.clone())) as u64)).wrapping_add(((__nm_btos(t_761.clone())) as u64));
if ((((((__nm_sbound(&*{t_759.clone()}, ((__nm_btos(t_760.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_759.clone()}, t_763)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_764 = __nm_sslice(&*{t_759}, ((__nm_btos(t_760)) as u64), ((__nm_btos(t_761)) as u64));
t_765 = __nm_cat(t_754, &*{t_764});
t_766 = Big::S(1i64);
t_767 = Big::S(36i64);
t_768 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_766.clone(), Big::S(0i64))) | (((__nm_blt(t_767.clone(), Big::S(0i64))) | (((__nm_blt(t_768.clone(), t_766.clone())) | (__nm_blt(__nm_bsub(t_768.clone(), t_766.clone()), t_767.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_769 = (((__nm_btos(t_766.clone())) as u64)).wrapping_add(((__nm_btos(t_767.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_766.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_769)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_770 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_766)) as u64), ((__nm_btos(t_767)) as u64));
t_771 = Big::S(14i64);
t_772 = Big::S(4i64);
t_773 = __nm_bofu(((__nm_sblen(&*{t_770.clone()})) as u128));
if (((__nm_blt(t_771.clone(), Big::S(0i64))) | (((__nm_blt(t_772.clone(), Big::S(0i64))) | (((__nm_blt(t_773.clone(), t_771.clone())) | (__nm_blt(__nm_bsub(t_773.clone(), t_771.clone()), t_772.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_774 = (((__nm_btos(t_771.clone())) as u64)).wrapping_add(((__nm_btos(t_772.clone())) as u64));
if ((((((__nm_sbound(&*{t_770.clone()}, ((__nm_btos(t_771.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_770.clone()}, t_774)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_775 = __nm_sslice(&*{t_770}, ((__nm_btos(t_771)) as u64), ((__nm_btos(t_772)) as u64));
t_776 = __nm_cat(t_765, &*{t_775});
t_777 = Big::S(1i64);
t_778 = Big::S(36i64);
t_779 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_777.clone(), Big::S(0i64))) | (((__nm_blt(t_778.clone(), Big::S(0i64))) | (((__nm_blt(t_779.clone(), t_777.clone())) | (__nm_blt(__nm_bsub(t_779.clone(), t_777.clone()), t_778.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_780 = (((__nm_btos(t_777.clone())) as u64)).wrapping_add(((__nm_btos(t_778.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_777.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_780)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_781 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_777)) as u64), ((__nm_btos(t_778)) as u64));
t_782 = Big::S(19i64);
t_783 = Big::S(4i64);
t_784 = __nm_bofu(((__nm_sblen(&*{t_781.clone()})) as u128));
if (((__nm_blt(t_782.clone(), Big::S(0i64))) | (((__nm_blt(t_783.clone(), Big::S(0i64))) | (((__nm_blt(t_784.clone(), t_782.clone())) | (__nm_blt(__nm_bsub(t_784.clone(), t_782.clone()), t_783.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_785 = (((__nm_btos(t_782.clone())) as u64)).wrapping_add(((__nm_btos(t_783.clone())) as u64));
if ((((((__nm_sbound(&*{t_781.clone()}, ((__nm_btos(t_782.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_781.clone()}, t_785)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_786 = __nm_sslice(&*{t_781}, ((__nm_btos(t_782)) as u64), ((__nm_btos(t_783)) as u64));
t_787 = __nm_cat(t_776, &*{t_786});
t_788 = Big::S(1i64);
t_789 = Big::S(36i64);
t_790 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_788.clone(), Big::S(0i64))) | (((__nm_blt(t_789.clone(), Big::S(0i64))) | (((__nm_blt(t_790.clone(), t_788.clone())) | (__nm_blt(__nm_bsub(t_790.clone(), t_788.clone()), t_789.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_791 = (((__nm_btos(t_788.clone())) as u64)).wrapping_add(((__nm_btos(t_789.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_788.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_791)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_792 = __nm_sslice(&*{t_11}, ((__nm_btos(t_788)) as u64), ((__nm_btos(t_789)) as u64));
t_793 = Big::S(24i64);
t_794 = Big::S(12i64);
t_795 = __nm_bofu(((__nm_sblen(&*{t_792.clone()})) as u128));
if (((__nm_blt(t_793.clone(), Big::S(0i64))) | (((__nm_blt(t_794.clone(), Big::S(0i64))) | (((__nm_blt(t_795.clone(), t_793.clone())) | (__nm_blt(__nm_bsub(t_795.clone(), t_793.clone()), t_794.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_796 = (((__nm_btos(t_793.clone())) as u64)).wrapping_add(((__nm_btos(t_794.clone())) as u64));
if ((((((__nm_sbound(&*{t_792.clone()}, ((__nm_btos(t_793.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_792.clone()}, t_796)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_797 = __nm_sslice(&*{t_792}, ((__nm_btos(t_793)) as u64), ((__nm_btos(t_794)) as u64));
t_798 = __nm_cat(t_787, &*{t_797});
t_799 = k_std_str_lower_ascii_e68674d5(t_798);
t_800 = Big::S(20i64);
t_801 = Big::S(12i64);
t_802 = __nm_bofu(((__nm_sblen(&*{t_799.clone()})) as u128));
if (((__nm_blt(t_800.clone(), Big::S(0i64))) | (((__nm_blt(t_801.clone(), Big::S(0i64))) | (((__nm_blt(t_802.clone(), t_800.clone())) | (__nm_blt(__nm_bsub(t_802.clone(), t_800.clone()), t_801.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_803 = (((__nm_btos(t_800.clone())) as u64)).wrapping_add(((__nm_btos(t_801.clone())) as u64));
if ((((((__nm_sbound(&*{t_799.clone()}, ((__nm_btos(t_800.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_799.clone()}, t_803)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_804 = __nm_sslice(&*{t_799}, ((__nm_btos(t_800)) as u64), ((__nm_btos(t_801)) as u64));
t_805 = __nm_cat(t_744, &*{t_804});
r_806 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_805)) };
return r_806;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o14(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_809: Big;
let mut t_810: Big;
let mut t_811: u8;
let mut r_1257: Tstd_Option_ac72a09a;
let mut r_1258: Tstd_Option_ac72a09a;
t_809 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
t_810 = Big::S(45i64);
t_811 = __nm_beq(t_809, t_810);
if (t_811) != 0 {
r_1257 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o15(t_11);
} else {
r_1257 = __nm_ce976b50b3a22bcf2();
}
r_1258 = r_1257;
return r_1258;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o15(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_812: Big;
let mut t_813: Big;
let mut t_814: Big;
let mut t_815: u64;
let mut t_816: Arc<String>;
let mut t_817: Arc<String>;
let mut t_818: u8;
let mut r_1256: Tstd_Option_ac72a09a;
let mut r_1257: Tstd_Option_ac72a09a;
t_812 = Big::S(0i64);
t_813 = Big::S(9i64);
t_814 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_812.clone(), Big::S(0i64))) | (((__nm_blt(t_813.clone(), Big::S(0i64))) | (((__nm_blt(t_814.clone(), t_812.clone())) | (__nm_blt(__nm_bsub(t_814.clone(), t_812.clone()), t_813.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_815 = (((__nm_btos(t_812.clone())) as u64)).wrapping_add(((__nm_btos(t_813.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_812.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_815)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_816 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_812)) as u64), ((__nm_btos(t_813)) as u64));
t_817 = k_std_str_lower_ascii_e68674d5(t_816);
t_818 = __nm_seq(&*{t_817}, &*{"urn:uuid:"});
if (t_818) != 0 {
r_1256 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o16(t_11);
} else {
r_1256 = __nm_ce976b50b3a22bcf2();
}
r_1257 = r_1256;
return r_1257;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o16(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_819: Big;
let mut t_820: Big;
let mut t_821: Big;
let mut t_822: u64;
let mut t_823: Arc<String>;
let mut t_824: Big;
let mut t_825: Big;
let mut t_826: u8;
let mut t_827: Big;
let mut t_828: Big;
let mut t_829: u8;
let mut t_830: Big;
let mut t_831: Big;
let mut t_832: Big;
let mut t_833: u64;
let mut t_834: Arc<String>;
let mut t_835: Big;
let mut t_836: Big;
let mut t_837: u8;
let mut t_838: Big;
let mut t_839: Big;
let mut t_840: u8;
let mut t_841: u8;
let mut t_842: Big;
let mut t_843: Big;
let mut t_844: Big;
let mut t_845: u64;
let mut t_846: Arc<String>;
let mut t_847: Big;
let mut t_848: Big;
let mut t_849: u8;
let mut t_850: Big;
let mut t_851: Big;
let mut t_852: u8;
let mut t_853: u8;
let mut t_854: Big;
let mut t_855: Big;
let mut t_856: Big;
let mut t_857: u64;
let mut t_858: Arc<String>;
let mut t_859: Big;
let mut t_860: Big;
let mut t_861: u8;
let mut t_862: Big;
let mut t_863: Big;
let mut t_864: u8;
let mut t_865: u8;
let mut r_1255: Tstd_Option_ac72a09a;
let mut r_1256: Tstd_Option_ac72a09a;
t_819 = Big::S(9i64);
t_820 = Big::S(36i64);
t_821 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_819.clone(), Big::S(0i64))) | (((__nm_blt(t_820.clone(), Big::S(0i64))) | (((__nm_blt(t_821.clone(), t_819.clone())) | (__nm_blt(__nm_bsub(t_821.clone(), t_819.clone()), t_820.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_822 = (((__nm_btos(t_819.clone())) as u64)).wrapping_add(((__nm_btos(t_820.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_819.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_822)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_823 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_819)) as u64), ((__nm_btos(t_820)) as u64));
t_824 = Big::S(8i64);
t_825 = __nm_bofu(((__nm_sblen(&*{t_823.clone()})) as u128));
if (((__nm_blt(t_824.clone(), Big::S(0i64))) | (__nm_ble(t_825, t_824.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_826 = __nm_sbat(&*{t_823}, ((__nm_btos(t_824)) as u64));
t_827 = __nm_bofu(((t_826) as u128));
t_828 = Big::S(45i64);
t_829 = __nm_beq(t_827, t_828);
t_830 = Big::S(9i64);
t_831 = Big::S(36i64);
t_832 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_830.clone(), Big::S(0i64))) | (((__nm_blt(t_831.clone(), Big::S(0i64))) | (((__nm_blt(t_832.clone(), t_830.clone())) | (__nm_blt(__nm_bsub(t_832.clone(), t_830.clone()), t_831.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_833 = (((__nm_btos(t_830.clone())) as u64)).wrapping_add(((__nm_btos(t_831.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_830.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_833)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_834 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_830)) as u64), ((__nm_btos(t_831)) as u64));
t_835 = Big::S(13i64);
t_836 = __nm_bofu(((__nm_sblen(&*{t_834.clone()})) as u128));
if (((__nm_blt(t_835.clone(), Big::S(0i64))) | (__nm_ble(t_836, t_835.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_837 = __nm_sbat(&*{t_834}, ((__nm_btos(t_835)) as u64));
t_838 = __nm_bofu(((t_837) as u128));
t_839 = Big::S(45i64);
t_840 = __nm_beq(t_838, t_839);
t_841 = ((t_829) & (t_840));
t_842 = Big::S(9i64);
t_843 = Big::S(36i64);
t_844 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_842.clone(), Big::S(0i64))) | (((__nm_blt(t_843.clone(), Big::S(0i64))) | (((__nm_blt(t_844.clone(), t_842.clone())) | (__nm_blt(__nm_bsub(t_844.clone(), t_842.clone()), t_843.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_845 = (((__nm_btos(t_842.clone())) as u64)).wrapping_add(((__nm_btos(t_843.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_842.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_845)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_846 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_842)) as u64), ((__nm_btos(t_843)) as u64));
t_847 = Big::S(18i64);
t_848 = __nm_bofu(((__nm_sblen(&*{t_846.clone()})) as u128));
if (((__nm_blt(t_847.clone(), Big::S(0i64))) | (__nm_ble(t_848, t_847.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_849 = __nm_sbat(&*{t_846}, ((__nm_btos(t_847)) as u64));
t_850 = __nm_bofu(((t_849) as u128));
t_851 = Big::S(45i64);
t_852 = __nm_beq(t_850, t_851);
t_853 = ((t_841) & (t_852));
t_854 = Big::S(9i64);
t_855 = Big::S(36i64);
t_856 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_854.clone(), Big::S(0i64))) | (((__nm_blt(t_855.clone(), Big::S(0i64))) | (((__nm_blt(t_856.clone(), t_854.clone())) | (__nm_blt(__nm_bsub(t_856.clone(), t_854.clone()), t_855.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_857 = (((__nm_btos(t_854.clone())) as u64)).wrapping_add(((__nm_btos(t_855.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_854.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_857)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_858 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_854)) as u64), ((__nm_btos(t_855)) as u64));
t_859 = Big::S(23i64);
t_860 = __nm_bofu(((__nm_sblen(&*{t_858.clone()})) as u128));
if (((__nm_blt(t_859.clone(), Big::S(0i64))) | (__nm_ble(t_860, t_859.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_861 = __nm_sbat(&*{t_858}, ((__nm_btos(t_859)) as u64));
t_862 = __nm_bofu(((t_861) as u128));
t_863 = Big::S(45i64);
t_864 = __nm_beq(t_862, t_863);
t_865 = ((t_853) & (t_864));
if (t_865) != 0 {
r_1255 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o17(t_11);
} else {
r_1255 = __nm_ce976b50b3a22bcf2();
}
r_1256 = r_1255;
return r_1256;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o17(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_889: Arc<dyn Fn(u8) -> u8>;
let mut t_890: Big;
let mut t_891: Big;
let mut t_892: Big;
let mut t_893: u64;
let mut t_894: Arc<String>;
let mut t_895: Big;
let mut t_896: Big;
let mut t_897: Big;
let mut t_898: u64;
let mut t_899: Arc<String>;
let mut t_900: Big;
let mut t_901: Big;
let mut t_902: Big;
let mut t_903: u64;
let mut t_904: Arc<String>;
let mut t_905: Big;
let mut t_906: Big;
let mut t_907: Big;
let mut t_908: u64;
let mut t_909: Arc<String>;
let mut t_910: Arc<String>;
let mut t_911: Big;
let mut t_912: Big;
let mut t_913: Big;
let mut t_914: u64;
let mut t_915: Arc<String>;
let mut t_916: Big;
let mut t_917: Big;
let mut t_918: Big;
let mut t_919: u64;
let mut t_920: Arc<String>;
let mut t_921: Arc<String>;
let mut t_922: Big;
let mut t_923: Big;
let mut t_924: Big;
let mut t_925: u64;
let mut t_926: Arc<String>;
let mut t_927: Big;
let mut t_928: Big;
let mut t_929: Big;
let mut t_930: u64;
let mut t_931: Arc<String>;
let mut t_932: Arc<String>;
let mut t_933: Big;
let mut t_934: Big;
let mut t_935: Big;
let mut t_936: u64;
let mut t_937: Arc<String>;
let mut t_938: Big;
let mut t_939: Big;
let mut t_940: Big;
let mut t_941: u64;
let mut t_942: Arc<String>;
let mut t_943: Arc<String>;
let mut t_944: Arc<Vec<u8>>;
let mut t_945: u8;
let mut r_1254: Tstd_Option_ac72a09a;
let mut r_1255: Tstd_Option_ac72a09a;
t_889 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_866(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_890 = Big::S(9i64);
t_891 = Big::S(36i64);
t_892 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_890.clone(), Big::S(0i64))) | (((__nm_blt(t_891.clone(), Big::S(0i64))) | (((__nm_blt(t_892.clone(), t_890.clone())) | (__nm_blt(__nm_bsub(t_892.clone(), t_890.clone()), t_891.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_893 = (((__nm_btos(t_890.clone())) as u64)).wrapping_add(((__nm_btos(t_891.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_890.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_893)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_894 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_890)) as u64), ((__nm_btos(t_891)) as u64));
t_895 = Big::S(0i64);
t_896 = Big::S(8i64);
t_897 = __nm_bofu(((__nm_sblen(&*{t_894.clone()})) as u128));
if (((__nm_blt(t_895.clone(), Big::S(0i64))) | (((__nm_blt(t_896.clone(), Big::S(0i64))) | (((__nm_blt(t_897.clone(), t_895.clone())) | (__nm_blt(__nm_bsub(t_897.clone(), t_895.clone()), t_896.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_898 = (((__nm_btos(t_895.clone())) as u64)).wrapping_add(((__nm_btos(t_896.clone())) as u64));
if ((((((__nm_sbound(&*{t_894.clone()}, ((__nm_btos(t_895.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_894.clone()}, t_898)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_899 = __nm_sslice(&*{t_894}, ((__nm_btos(t_895)) as u64), ((__nm_btos(t_896)) as u64));
t_900 = Big::S(9i64);
t_901 = Big::S(36i64);
t_902 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_900.clone(), Big::S(0i64))) | (((__nm_blt(t_901.clone(), Big::S(0i64))) | (((__nm_blt(t_902.clone(), t_900.clone())) | (__nm_blt(__nm_bsub(t_902.clone(), t_900.clone()), t_901.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_903 = (((__nm_btos(t_900.clone())) as u64)).wrapping_add(((__nm_btos(t_901.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_900.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_903)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_904 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_900)) as u64), ((__nm_btos(t_901)) as u64));
t_905 = Big::S(9i64);
t_906 = Big::S(4i64);
t_907 = __nm_bofu(((__nm_sblen(&*{t_904.clone()})) as u128));
if (((__nm_blt(t_905.clone(), Big::S(0i64))) | (((__nm_blt(t_906.clone(), Big::S(0i64))) | (((__nm_blt(t_907.clone(), t_905.clone())) | (__nm_blt(__nm_bsub(t_907.clone(), t_905.clone()), t_906.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_908 = (((__nm_btos(t_905.clone())) as u64)).wrapping_add(((__nm_btos(t_906.clone())) as u64));
if ((((((__nm_sbound(&*{t_904.clone()}, ((__nm_btos(t_905.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_904.clone()}, t_908)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_909 = __nm_sslice(&*{t_904}, ((__nm_btos(t_905)) as u64), ((__nm_btos(t_906)) as u64));
t_910 = __nm_cat(t_899, &*{t_909});
t_911 = Big::S(9i64);
t_912 = Big::S(36i64);
t_913 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_911.clone(), Big::S(0i64))) | (((__nm_blt(t_912.clone(), Big::S(0i64))) | (((__nm_blt(t_913.clone(), t_911.clone())) | (__nm_blt(__nm_bsub(t_913.clone(), t_911.clone()), t_912.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_914 = (((__nm_btos(t_911.clone())) as u64)).wrapping_add(((__nm_btos(t_912.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_911.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_914)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_915 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_911)) as u64), ((__nm_btos(t_912)) as u64));
t_916 = Big::S(14i64);
t_917 = Big::S(4i64);
t_918 = __nm_bofu(((__nm_sblen(&*{t_915.clone()})) as u128));
if (((__nm_blt(t_916.clone(), Big::S(0i64))) | (((__nm_blt(t_917.clone(), Big::S(0i64))) | (((__nm_blt(t_918.clone(), t_916.clone())) | (__nm_blt(__nm_bsub(t_918.clone(), t_916.clone()), t_917.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_919 = (((__nm_btos(t_916.clone())) as u64)).wrapping_add(((__nm_btos(t_917.clone())) as u64));
if ((((((__nm_sbound(&*{t_915.clone()}, ((__nm_btos(t_916.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_915.clone()}, t_919)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_920 = __nm_sslice(&*{t_915}, ((__nm_btos(t_916)) as u64), ((__nm_btos(t_917)) as u64));
t_921 = __nm_cat(t_910, &*{t_920});
t_922 = Big::S(9i64);
t_923 = Big::S(36i64);
t_924 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_922.clone(), Big::S(0i64))) | (((__nm_blt(t_923.clone(), Big::S(0i64))) | (((__nm_blt(t_924.clone(), t_922.clone())) | (__nm_blt(__nm_bsub(t_924.clone(), t_922.clone()), t_923.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_925 = (((__nm_btos(t_922.clone())) as u64)).wrapping_add(((__nm_btos(t_923.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_922.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_925)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_926 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_922)) as u64), ((__nm_btos(t_923)) as u64));
t_927 = Big::S(19i64);
t_928 = Big::S(4i64);
t_929 = __nm_bofu(((__nm_sblen(&*{t_926.clone()})) as u128));
if (((__nm_blt(t_927.clone(), Big::S(0i64))) | (((__nm_blt(t_928.clone(), Big::S(0i64))) | (((__nm_blt(t_929.clone(), t_927.clone())) | (__nm_blt(__nm_bsub(t_929.clone(), t_927.clone()), t_928.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_930 = (((__nm_btos(t_927.clone())) as u64)).wrapping_add(((__nm_btos(t_928.clone())) as u64));
if ((((((__nm_sbound(&*{t_926.clone()}, ((__nm_btos(t_927.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_926.clone()}, t_930)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_931 = __nm_sslice(&*{t_926}, ((__nm_btos(t_927)) as u64), ((__nm_btos(t_928)) as u64));
t_932 = __nm_cat(t_921, &*{t_931});
t_933 = Big::S(9i64);
t_934 = Big::S(36i64);
t_935 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_933.clone(), Big::S(0i64))) | (((__nm_blt(t_934.clone(), Big::S(0i64))) | (((__nm_blt(t_935.clone(), t_933.clone())) | (__nm_blt(__nm_bsub(t_935.clone(), t_933.clone()), t_934.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_936 = (((__nm_btos(t_933.clone())) as u64)).wrapping_add(((__nm_btos(t_934.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_933.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_936)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_937 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_933)) as u64), ((__nm_btos(t_934)) as u64));
t_938 = Big::S(24i64);
t_939 = Big::S(12i64);
t_940 = __nm_bofu(((__nm_sblen(&*{t_937.clone()})) as u128));
if (((__nm_blt(t_938.clone(), Big::S(0i64))) | (((__nm_blt(t_939.clone(), Big::S(0i64))) | (((__nm_blt(t_940.clone(), t_938.clone())) | (__nm_blt(__nm_bsub(t_940.clone(), t_938.clone()), t_939.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_941 = (((__nm_btos(t_938.clone())) as u64)).wrapping_add(((__nm_btos(t_939.clone())) as u64));
if ((((((__nm_sbound(&*{t_937.clone()}, ((__nm_btos(t_938.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_937.clone()}, t_941)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_942 = __nm_sslice(&*{t_937}, ((__nm_btos(t_938)) as u64), ((__nm_btos(t_939)) as u64));
t_943 = __nm_cat(t_932, &*{t_942});
t_944 = k_std_str_bytes_33c0a508(t_943);
t_945 = k_std_array_all_2c953a97_u(t_889, t_944);
if (t_945) != 0 {
r_1254 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o18(t_11);
} else {
r_1254 = __nm_ce976b50b3a22bcf2();
}
r_1255 = r_1254;
return r_1255;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o18(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_946: Big;
let mut t_947: Big;
let mut t_948: Big;
let mut t_949: u64;
let mut t_950: Arc<String>;
let mut t_951: Big;
let mut t_952: Big;
let mut t_953: Big;
let mut t_954: u64;
let mut t_955: Arc<String>;
let mut t_956: Big;
let mut t_957: Big;
let mut t_958: Big;
let mut t_959: u64;
let mut t_960: Arc<String>;
let mut t_961: Big;
let mut t_962: Big;
let mut t_963: Big;
let mut t_964: u64;
let mut t_965: Arc<String>;
let mut t_966: Arc<String>;
let mut t_967: Big;
let mut t_968: Big;
let mut t_969: Big;
let mut t_970: u64;
let mut t_971: Arc<String>;
let mut t_972: Big;
let mut t_973: Big;
let mut t_974: Big;
let mut t_975: u64;
let mut t_976: Arc<String>;
let mut t_977: Arc<String>;
let mut t_978: Big;
let mut t_979: Big;
let mut t_980: Big;
let mut t_981: u64;
let mut t_982: Arc<String>;
let mut t_983: Big;
let mut t_984: Big;
let mut t_985: Big;
let mut t_986: u64;
let mut t_987: Arc<String>;
let mut t_988: Arc<String>;
let mut t_989: Big;
let mut t_990: Big;
let mut t_991: Big;
let mut t_992: u64;
let mut t_993: Arc<String>;
let mut t_994: Big;
let mut t_995: Big;
let mut t_996: Big;
let mut t_997: u64;
let mut t_998: Arc<String>;
let mut t_999: Arc<String>;
let mut t_1000: Arc<String>;
let mut t_1001: Big;
let mut t_1002: Big;
let mut t_1003: Big;
let mut t_1004: u64;
let mut t_1005: Arc<String>;
let mut t_1006: Arc<String>;
let mut t_1007: Big;
let mut t_1008: Big;
let mut t_1009: Big;
let mut t_1010: u64;
let mut t_1011: Arc<String>;
let mut t_1012: Big;
let mut t_1013: Big;
let mut t_1014: Big;
let mut t_1015: u64;
let mut t_1016: Arc<String>;
let mut t_1017: Big;
let mut t_1018: Big;
let mut t_1019: Big;
let mut t_1020: u64;
let mut t_1021: Arc<String>;
let mut t_1022: Big;
let mut t_1023: Big;
let mut t_1024: Big;
let mut t_1025: u64;
let mut t_1026: Arc<String>;
let mut t_1027: Arc<String>;
let mut t_1028: Big;
let mut t_1029: Big;
let mut t_1030: Big;
let mut t_1031: u64;
let mut t_1032: Arc<String>;
let mut t_1033: Big;
let mut t_1034: Big;
let mut t_1035: Big;
let mut t_1036: u64;
let mut t_1037: Arc<String>;
let mut t_1038: Arc<String>;
let mut t_1039: Big;
let mut t_1040: Big;
let mut t_1041: Big;
let mut t_1042: u64;
let mut t_1043: Arc<String>;
let mut t_1044: Big;
let mut t_1045: Big;
let mut t_1046: Big;
let mut t_1047: u64;
let mut t_1048: Arc<String>;
let mut t_1049: Arc<String>;
let mut t_1050: Big;
let mut t_1051: Big;
let mut t_1052: Big;
let mut t_1053: u64;
let mut t_1054: Arc<String>;
let mut t_1055: Big;
let mut t_1056: Big;
let mut t_1057: Big;
let mut t_1058: u64;
let mut t_1059: Arc<String>;
let mut t_1060: Arc<String>;
let mut t_1061: Arc<String>;
let mut t_1062: Big;
let mut t_1063: Big;
let mut t_1064: Big;
let mut t_1065: u64;
let mut t_1066: Arc<String>;
let mut t_1067: Arc<String>;
let mut t_1068: Arc<String>;
let mut t_1069: Big;
let mut t_1070: Big;
let mut t_1071: Big;
let mut t_1072: u64;
let mut t_1073: Arc<String>;
let mut t_1074: Big;
let mut t_1075: Big;
let mut t_1076: Big;
let mut t_1077: u64;
let mut t_1078: Arc<String>;
let mut t_1079: Big;
let mut t_1080: Big;
let mut t_1081: Big;
let mut t_1082: u64;
let mut t_1083: Arc<String>;
let mut t_1084: Big;
let mut t_1085: Big;
let mut t_1086: Big;
let mut t_1087: u64;
let mut t_1088: Arc<String>;
let mut t_1089: Arc<String>;
let mut t_1090: Big;
let mut t_1091: Big;
let mut t_1092: Big;
let mut t_1093: u64;
let mut t_1094: Arc<String>;
let mut t_1095: Big;
let mut t_1096: Big;
let mut t_1097: Big;
let mut t_1098: u64;
let mut t_1099: Arc<String>;
let mut t_1100: Arc<String>;
let mut t_1101: Big;
let mut t_1102: Big;
let mut t_1103: Big;
let mut t_1104: u64;
let mut t_1105: Arc<String>;
let mut t_1106: Big;
let mut t_1107: Big;
let mut t_1108: Big;
let mut t_1109: u64;
let mut t_1110: Arc<String>;
let mut t_1111: Arc<String>;
let mut t_1112: Big;
let mut t_1113: Big;
let mut t_1114: Big;
let mut t_1115: u64;
let mut t_1116: Arc<String>;
let mut t_1117: Big;
let mut t_1118: Big;
let mut t_1119: Big;
let mut t_1120: u64;
let mut t_1121: Arc<String>;
let mut t_1122: Arc<String>;
let mut t_1123: Arc<String>;
let mut t_1124: Big;
let mut t_1125: Big;
let mut t_1126: Big;
let mut t_1127: u64;
let mut t_1128: Arc<String>;
let mut t_1129: Arc<String>;
let mut t_1130: Arc<String>;
let mut t_1131: Big;
let mut t_1132: Big;
let mut t_1133: Big;
let mut t_1134: u64;
let mut t_1135: Arc<String>;
let mut t_1136: Big;
let mut t_1137: Big;
let mut t_1138: Big;
let mut t_1139: u64;
let mut t_1140: Arc<String>;
let mut t_1141: Big;
let mut t_1142: Big;
let mut t_1143: Big;
let mut t_1144: u64;
let mut t_1145: Arc<String>;
let mut t_1146: Big;
let mut t_1147: Big;
let mut t_1148: Big;
let mut t_1149: u64;
let mut t_1150: Arc<String>;
let mut t_1151: Arc<String>;
let mut t_1152: Big;
let mut t_1153: Big;
let mut t_1154: Big;
let mut t_1155: u64;
let mut t_1156: Arc<String>;
let mut t_1157: Big;
let mut t_1158: Big;
let mut t_1159: Big;
let mut t_1160: u64;
let mut t_1161: Arc<String>;
let mut t_1162: Arc<String>;
let mut t_1163: Big;
let mut t_1164: Big;
let mut t_1165: Big;
let mut t_1166: u64;
let mut t_1167: Arc<String>;
let mut t_1168: Big;
let mut t_1169: Big;
let mut t_1170: Big;
let mut t_1171: u64;
let mut t_1172: Arc<String>;
let mut t_1173: Arc<String>;
let mut t_1174: Big;
let mut t_1175: Big;
let mut t_1176: Big;
let mut t_1177: u64;
let mut t_1178: Arc<String>;
let mut t_1179: Big;
let mut t_1180: Big;
let mut t_1181: Big;
let mut t_1182: u64;
let mut t_1183: Arc<String>;
let mut t_1184: Arc<String>;
let mut t_1185: Arc<String>;
let mut t_1186: Big;
let mut t_1187: Big;
let mut t_1188: Big;
let mut t_1189: u64;
let mut t_1190: Arc<String>;
let mut t_1191: Arc<String>;
let mut t_1192: Arc<String>;
let mut t_1193: Big;
let mut t_1194: Big;
let mut t_1195: Big;
let mut t_1196: u64;
let mut t_1197: Arc<String>;
let mut t_1198: Big;
let mut t_1199: Big;
let mut t_1200: Big;
let mut t_1201: u64;
let mut t_1202: Arc<String>;
let mut t_1203: Big;
let mut t_1204: Big;
let mut t_1205: Big;
let mut t_1206: u64;
let mut t_1207: Arc<String>;
let mut t_1208: Big;
let mut t_1209: Big;
let mut t_1210: Big;
let mut t_1211: u64;
let mut t_1212: Arc<String>;
let mut t_1213: Arc<String>;
let mut t_1214: Big;
let mut t_1215: Big;
let mut t_1216: Big;
let mut t_1217: u64;
let mut t_1218: Arc<String>;
let mut t_1219: Big;
let mut t_1220: Big;
let mut t_1221: Big;
let mut t_1222: u64;
let mut t_1223: Arc<String>;
let mut t_1224: Arc<String>;
let mut t_1225: Big;
let mut t_1226: Big;
let mut t_1227: Big;
let mut t_1228: u64;
let mut t_1229: Arc<String>;
let mut t_1230: Big;
let mut t_1231: Big;
let mut t_1232: Big;
let mut t_1233: u64;
let mut t_1234: Arc<String>;
let mut t_1235: Arc<String>;
let mut t_1236: Big;
let mut t_1237: Big;
let mut t_1238: Big;
let mut t_1239: u64;
let mut t_1240: Arc<String>;
let mut t_1241: Big;
let mut t_1242: Big;
let mut t_1243: Big;
let mut t_1244: u64;
let mut t_1245: Arc<String>;
let mut t_1246: Arc<String>;
let mut t_1247: Arc<String>;
let mut t_1248: Big;
let mut t_1249: Big;
let mut t_1250: Big;
let mut t_1251: u64;
let mut t_1252: Arc<String>;
let mut t_1253: Arc<String>;
let mut r_1254: Tstd_Option_ac72a09a;
t_946 = Big::S(9i64);
t_947 = Big::S(36i64);
t_948 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_946.clone(), Big::S(0i64))) | (((__nm_blt(t_947.clone(), Big::S(0i64))) | (((__nm_blt(t_948.clone(), t_946.clone())) | (__nm_blt(__nm_bsub(t_948.clone(), t_946.clone()), t_947.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_949 = (((__nm_btos(t_946.clone())) as u64)).wrapping_add(((__nm_btos(t_947.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_946.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_949)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_950 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_946)) as u64), ((__nm_btos(t_947)) as u64));
t_951 = Big::S(0i64);
t_952 = Big::S(8i64);
t_953 = __nm_bofu(((__nm_sblen(&*{t_950.clone()})) as u128));
if (((__nm_blt(t_951.clone(), Big::S(0i64))) | (((__nm_blt(t_952.clone(), Big::S(0i64))) | (((__nm_blt(t_953.clone(), t_951.clone())) | (__nm_blt(__nm_bsub(t_953.clone(), t_951.clone()), t_952.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_954 = (((__nm_btos(t_951.clone())) as u64)).wrapping_add(((__nm_btos(t_952.clone())) as u64));
if ((((((__nm_sbound(&*{t_950.clone()}, ((__nm_btos(t_951.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_950.clone()}, t_954)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_955 = __nm_sslice(&*{t_950}, ((__nm_btos(t_951)) as u64), ((__nm_btos(t_952)) as u64));
t_956 = Big::S(9i64);
t_957 = Big::S(36i64);
t_958 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_956.clone(), Big::S(0i64))) | (((__nm_blt(t_957.clone(), Big::S(0i64))) | (((__nm_blt(t_958.clone(), t_956.clone())) | (__nm_blt(__nm_bsub(t_958.clone(), t_956.clone()), t_957.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_959 = (((__nm_btos(t_956.clone())) as u64)).wrapping_add(((__nm_btos(t_957.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_956.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_959)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_960 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_956)) as u64), ((__nm_btos(t_957)) as u64));
t_961 = Big::S(9i64);
t_962 = Big::S(4i64);
t_963 = __nm_bofu(((__nm_sblen(&*{t_960.clone()})) as u128));
if (((__nm_blt(t_961.clone(), Big::S(0i64))) | (((__nm_blt(t_962.clone(), Big::S(0i64))) | (((__nm_blt(t_963.clone(), t_961.clone())) | (__nm_blt(__nm_bsub(t_963.clone(), t_961.clone()), t_962.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_964 = (((__nm_btos(t_961.clone())) as u64)).wrapping_add(((__nm_btos(t_962.clone())) as u64));
if ((((((__nm_sbound(&*{t_960.clone()}, ((__nm_btos(t_961.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_960.clone()}, t_964)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_965 = __nm_sslice(&*{t_960}, ((__nm_btos(t_961)) as u64), ((__nm_btos(t_962)) as u64));
t_966 = __nm_cat(t_955, &*{t_965});
t_967 = Big::S(9i64);
t_968 = Big::S(36i64);
t_969 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_967.clone(), Big::S(0i64))) | (((__nm_blt(t_968.clone(), Big::S(0i64))) | (((__nm_blt(t_969.clone(), t_967.clone())) | (__nm_blt(__nm_bsub(t_969.clone(), t_967.clone()), t_968.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_970 = (((__nm_btos(t_967.clone())) as u64)).wrapping_add(((__nm_btos(t_968.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_967.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_970)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_971 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_967)) as u64), ((__nm_btos(t_968)) as u64));
t_972 = Big::S(14i64);
t_973 = Big::S(4i64);
t_974 = __nm_bofu(((__nm_sblen(&*{t_971.clone()})) as u128));
if (((__nm_blt(t_972.clone(), Big::S(0i64))) | (((__nm_blt(t_973.clone(), Big::S(0i64))) | (((__nm_blt(t_974.clone(), t_972.clone())) | (__nm_blt(__nm_bsub(t_974.clone(), t_972.clone()), t_973.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_975 = (((__nm_btos(t_972.clone())) as u64)).wrapping_add(((__nm_btos(t_973.clone())) as u64));
if ((((((__nm_sbound(&*{t_971.clone()}, ((__nm_btos(t_972.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_971.clone()}, t_975)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_976 = __nm_sslice(&*{t_971}, ((__nm_btos(t_972)) as u64), ((__nm_btos(t_973)) as u64));
t_977 = __nm_cat(t_966, &*{t_976});
t_978 = Big::S(9i64);
t_979 = Big::S(36i64);
t_980 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_978.clone(), Big::S(0i64))) | (((__nm_blt(t_979.clone(), Big::S(0i64))) | (((__nm_blt(t_980.clone(), t_978.clone())) | (__nm_blt(__nm_bsub(t_980.clone(), t_978.clone()), t_979.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_981 = (((__nm_btos(t_978.clone())) as u64)).wrapping_add(((__nm_btos(t_979.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_978.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_981)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_982 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_978)) as u64), ((__nm_btos(t_979)) as u64));
t_983 = Big::S(19i64);
t_984 = Big::S(4i64);
t_985 = __nm_bofu(((__nm_sblen(&*{t_982.clone()})) as u128));
if (((__nm_blt(t_983.clone(), Big::S(0i64))) | (((__nm_blt(t_984.clone(), Big::S(0i64))) | (((__nm_blt(t_985.clone(), t_983.clone())) | (__nm_blt(__nm_bsub(t_985.clone(), t_983.clone()), t_984.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_986 = (((__nm_btos(t_983.clone())) as u64)).wrapping_add(((__nm_btos(t_984.clone())) as u64));
if ((((((__nm_sbound(&*{t_982.clone()}, ((__nm_btos(t_983.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_982.clone()}, t_986)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_987 = __nm_sslice(&*{t_982}, ((__nm_btos(t_983)) as u64), ((__nm_btos(t_984)) as u64));
t_988 = __nm_cat(t_977, &*{t_987});
t_989 = Big::S(9i64);
t_990 = Big::S(36i64);
t_991 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_989.clone(), Big::S(0i64))) | (((__nm_blt(t_990.clone(), Big::S(0i64))) | (((__nm_blt(t_991.clone(), t_989.clone())) | (__nm_blt(__nm_bsub(t_991.clone(), t_989.clone()), t_990.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_992 = (((__nm_btos(t_989.clone())) as u64)).wrapping_add(((__nm_btos(t_990.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_989.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_992)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_993 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_989)) as u64), ((__nm_btos(t_990)) as u64));
t_994 = Big::S(24i64);
t_995 = Big::S(12i64);
t_996 = __nm_bofu(((__nm_sblen(&*{t_993.clone()})) as u128));
if (((__nm_blt(t_994.clone(), Big::S(0i64))) | (((__nm_blt(t_995.clone(), Big::S(0i64))) | (((__nm_blt(t_996.clone(), t_994.clone())) | (__nm_blt(__nm_bsub(t_996.clone(), t_994.clone()), t_995.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_997 = (((__nm_btos(t_994.clone())) as u64)).wrapping_add(((__nm_btos(t_995.clone())) as u64));
if ((((((__nm_sbound(&*{t_993.clone()}, ((__nm_btos(t_994.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_993.clone()}, t_997)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_998 = __nm_sslice(&*{t_993}, ((__nm_btos(t_994)) as u64), ((__nm_btos(t_995)) as u64));
t_999 = __nm_cat(t_988, &*{t_998});
t_1000 = k_std_str_lower_ascii_e68674d5(t_999);
t_1001 = Big::S(0i64);
t_1002 = Big::S(8i64);
t_1003 = __nm_bofu(((__nm_sblen(&*{t_1000.clone()})) as u128));
if (((__nm_blt(t_1001.clone(), Big::S(0i64))) | (((__nm_blt(t_1002.clone(), Big::S(0i64))) | (((__nm_blt(t_1003.clone(), t_1001.clone())) | (__nm_blt(__nm_bsub(t_1003.clone(), t_1001.clone()), t_1002.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1004 = (((__nm_btos(t_1001.clone())) as u64)).wrapping_add(((__nm_btos(t_1002.clone())) as u64));
if ((((((__nm_sbound(&*{t_1000.clone()}, ((__nm_btos(t_1001.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1000.clone()}, t_1004)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1005 = __nm_sslice(&*{t_1000}, ((__nm_btos(t_1001)) as u64), ((__nm_btos(t_1002)) as u64));
t_1006 = __nm_cat(t_1005, &*{"-"});
t_1007 = Big::S(9i64);
t_1008 = Big::S(36i64);
t_1009 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1007.clone(), Big::S(0i64))) | (((__nm_blt(t_1008.clone(), Big::S(0i64))) | (((__nm_blt(t_1009.clone(), t_1007.clone())) | (__nm_blt(__nm_bsub(t_1009.clone(), t_1007.clone()), t_1008.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1010 = (((__nm_btos(t_1007.clone())) as u64)).wrapping_add(((__nm_btos(t_1008.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1007.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1010)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1011 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1007)) as u64), ((__nm_btos(t_1008)) as u64));
t_1012 = Big::S(0i64);
t_1013 = Big::S(8i64);
t_1014 = __nm_bofu(((__nm_sblen(&*{t_1011.clone()})) as u128));
if (((__nm_blt(t_1012.clone(), Big::S(0i64))) | (((__nm_blt(t_1013.clone(), Big::S(0i64))) | (((__nm_blt(t_1014.clone(), t_1012.clone())) | (__nm_blt(__nm_bsub(t_1014.clone(), t_1012.clone()), t_1013.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1015 = (((__nm_btos(t_1012.clone())) as u64)).wrapping_add(((__nm_btos(t_1013.clone())) as u64));
if ((((((__nm_sbound(&*{t_1011.clone()}, ((__nm_btos(t_1012.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1011.clone()}, t_1015)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1016 = __nm_sslice(&*{t_1011}, ((__nm_btos(t_1012)) as u64), ((__nm_btos(t_1013)) as u64));
t_1017 = Big::S(9i64);
t_1018 = Big::S(36i64);
t_1019 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1017.clone(), Big::S(0i64))) | (((__nm_blt(t_1018.clone(), Big::S(0i64))) | (((__nm_blt(t_1019.clone(), t_1017.clone())) | (__nm_blt(__nm_bsub(t_1019.clone(), t_1017.clone()), t_1018.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1020 = (((__nm_btos(t_1017.clone())) as u64)).wrapping_add(((__nm_btos(t_1018.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1017.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1020)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1021 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1017)) as u64), ((__nm_btos(t_1018)) as u64));
t_1022 = Big::S(9i64);
t_1023 = Big::S(4i64);
t_1024 = __nm_bofu(((__nm_sblen(&*{t_1021.clone()})) as u128));
if (((__nm_blt(t_1022.clone(), Big::S(0i64))) | (((__nm_blt(t_1023.clone(), Big::S(0i64))) | (((__nm_blt(t_1024.clone(), t_1022.clone())) | (__nm_blt(__nm_bsub(t_1024.clone(), t_1022.clone()), t_1023.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1025 = (((__nm_btos(t_1022.clone())) as u64)).wrapping_add(((__nm_btos(t_1023.clone())) as u64));
if ((((((__nm_sbound(&*{t_1021.clone()}, ((__nm_btos(t_1022.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1021.clone()}, t_1025)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1026 = __nm_sslice(&*{t_1021}, ((__nm_btos(t_1022)) as u64), ((__nm_btos(t_1023)) as u64));
t_1027 = __nm_cat(t_1016, &*{t_1026});
t_1028 = Big::S(9i64);
t_1029 = Big::S(36i64);
t_1030 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1028.clone(), Big::S(0i64))) | (((__nm_blt(t_1029.clone(), Big::S(0i64))) | (((__nm_blt(t_1030.clone(), t_1028.clone())) | (__nm_blt(__nm_bsub(t_1030.clone(), t_1028.clone()), t_1029.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1031 = (((__nm_btos(t_1028.clone())) as u64)).wrapping_add(((__nm_btos(t_1029.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1028.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1031)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1032 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1028)) as u64), ((__nm_btos(t_1029)) as u64));
t_1033 = Big::S(14i64);
t_1034 = Big::S(4i64);
t_1035 = __nm_bofu(((__nm_sblen(&*{t_1032.clone()})) as u128));
if (((__nm_blt(t_1033.clone(), Big::S(0i64))) | (((__nm_blt(t_1034.clone(), Big::S(0i64))) | (((__nm_blt(t_1035.clone(), t_1033.clone())) | (__nm_blt(__nm_bsub(t_1035.clone(), t_1033.clone()), t_1034.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1036 = (((__nm_btos(t_1033.clone())) as u64)).wrapping_add(((__nm_btos(t_1034.clone())) as u64));
if ((((((__nm_sbound(&*{t_1032.clone()}, ((__nm_btos(t_1033.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1032.clone()}, t_1036)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1037 = __nm_sslice(&*{t_1032}, ((__nm_btos(t_1033)) as u64), ((__nm_btos(t_1034)) as u64));
t_1038 = __nm_cat(t_1027, &*{t_1037});
t_1039 = Big::S(9i64);
t_1040 = Big::S(36i64);
t_1041 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1039.clone(), Big::S(0i64))) | (((__nm_blt(t_1040.clone(), Big::S(0i64))) | (((__nm_blt(t_1041.clone(), t_1039.clone())) | (__nm_blt(__nm_bsub(t_1041.clone(), t_1039.clone()), t_1040.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1042 = (((__nm_btos(t_1039.clone())) as u64)).wrapping_add(((__nm_btos(t_1040.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1039.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1042)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1043 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1039)) as u64), ((__nm_btos(t_1040)) as u64));
t_1044 = Big::S(19i64);
t_1045 = Big::S(4i64);
t_1046 = __nm_bofu(((__nm_sblen(&*{t_1043.clone()})) as u128));
if (((__nm_blt(t_1044.clone(), Big::S(0i64))) | (((__nm_blt(t_1045.clone(), Big::S(0i64))) | (((__nm_blt(t_1046.clone(), t_1044.clone())) | (__nm_blt(__nm_bsub(t_1046.clone(), t_1044.clone()), t_1045.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1047 = (((__nm_btos(t_1044.clone())) as u64)).wrapping_add(((__nm_btos(t_1045.clone())) as u64));
if ((((((__nm_sbound(&*{t_1043.clone()}, ((__nm_btos(t_1044.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1043.clone()}, t_1047)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1048 = __nm_sslice(&*{t_1043}, ((__nm_btos(t_1044)) as u64), ((__nm_btos(t_1045)) as u64));
t_1049 = __nm_cat(t_1038, &*{t_1048});
t_1050 = Big::S(9i64);
t_1051 = Big::S(36i64);
t_1052 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1050.clone(), Big::S(0i64))) | (((__nm_blt(t_1051.clone(), Big::S(0i64))) | (((__nm_blt(t_1052.clone(), t_1050.clone())) | (__nm_blt(__nm_bsub(t_1052.clone(), t_1050.clone()), t_1051.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1053 = (((__nm_btos(t_1050.clone())) as u64)).wrapping_add(((__nm_btos(t_1051.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1050.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1053)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1054 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1050)) as u64), ((__nm_btos(t_1051)) as u64));
t_1055 = Big::S(24i64);
t_1056 = Big::S(12i64);
t_1057 = __nm_bofu(((__nm_sblen(&*{t_1054.clone()})) as u128));
if (((__nm_blt(t_1055.clone(), Big::S(0i64))) | (((__nm_blt(t_1056.clone(), Big::S(0i64))) | (((__nm_blt(t_1057.clone(), t_1055.clone())) | (__nm_blt(__nm_bsub(t_1057.clone(), t_1055.clone()), t_1056.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1058 = (((__nm_btos(t_1055.clone())) as u64)).wrapping_add(((__nm_btos(t_1056.clone())) as u64));
if ((((((__nm_sbound(&*{t_1054.clone()}, ((__nm_btos(t_1055.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1054.clone()}, t_1058)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1059 = __nm_sslice(&*{t_1054}, ((__nm_btos(t_1055)) as u64), ((__nm_btos(t_1056)) as u64));
t_1060 = __nm_cat(t_1049, &*{t_1059});
t_1061 = k_std_str_lower_ascii_e68674d5(t_1060);
t_1062 = Big::S(8i64);
t_1063 = Big::S(4i64);
t_1064 = __nm_bofu(((__nm_sblen(&*{t_1061.clone()})) as u128));
if (((__nm_blt(t_1062.clone(), Big::S(0i64))) | (((__nm_blt(t_1063.clone(), Big::S(0i64))) | (((__nm_blt(t_1064.clone(), t_1062.clone())) | (__nm_blt(__nm_bsub(t_1064.clone(), t_1062.clone()), t_1063.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1065 = (((__nm_btos(t_1062.clone())) as u64)).wrapping_add(((__nm_btos(t_1063.clone())) as u64));
if ((((((__nm_sbound(&*{t_1061.clone()}, ((__nm_btos(t_1062.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1061.clone()}, t_1065)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1066 = __nm_sslice(&*{t_1061}, ((__nm_btos(t_1062)) as u64), ((__nm_btos(t_1063)) as u64));
t_1067 = __nm_cat(t_1006, &*{t_1066});
t_1068 = __nm_cat(t_1067, &*{"-"});
t_1069 = Big::S(9i64);
t_1070 = Big::S(36i64);
t_1071 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1069.clone(), Big::S(0i64))) | (((__nm_blt(t_1070.clone(), Big::S(0i64))) | (((__nm_blt(t_1071.clone(), t_1069.clone())) | (__nm_blt(__nm_bsub(t_1071.clone(), t_1069.clone()), t_1070.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1072 = (((__nm_btos(t_1069.clone())) as u64)).wrapping_add(((__nm_btos(t_1070.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1069.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1072)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1073 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1069)) as u64), ((__nm_btos(t_1070)) as u64));
t_1074 = Big::S(0i64);
t_1075 = Big::S(8i64);
t_1076 = __nm_bofu(((__nm_sblen(&*{t_1073.clone()})) as u128));
if (((__nm_blt(t_1074.clone(), Big::S(0i64))) | (((__nm_blt(t_1075.clone(), Big::S(0i64))) | (((__nm_blt(t_1076.clone(), t_1074.clone())) | (__nm_blt(__nm_bsub(t_1076.clone(), t_1074.clone()), t_1075.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1077 = (((__nm_btos(t_1074.clone())) as u64)).wrapping_add(((__nm_btos(t_1075.clone())) as u64));
if ((((((__nm_sbound(&*{t_1073.clone()}, ((__nm_btos(t_1074.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1073.clone()}, t_1077)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1078 = __nm_sslice(&*{t_1073}, ((__nm_btos(t_1074)) as u64), ((__nm_btos(t_1075)) as u64));
t_1079 = Big::S(9i64);
t_1080 = Big::S(36i64);
t_1081 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1079.clone(), Big::S(0i64))) | (((__nm_blt(t_1080.clone(), Big::S(0i64))) | (((__nm_blt(t_1081.clone(), t_1079.clone())) | (__nm_blt(__nm_bsub(t_1081.clone(), t_1079.clone()), t_1080.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1082 = (((__nm_btos(t_1079.clone())) as u64)).wrapping_add(((__nm_btos(t_1080.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1079.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1082)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1083 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1079)) as u64), ((__nm_btos(t_1080)) as u64));
t_1084 = Big::S(9i64);
t_1085 = Big::S(4i64);
t_1086 = __nm_bofu(((__nm_sblen(&*{t_1083.clone()})) as u128));
if (((__nm_blt(t_1084.clone(), Big::S(0i64))) | (((__nm_blt(t_1085.clone(), Big::S(0i64))) | (((__nm_blt(t_1086.clone(), t_1084.clone())) | (__nm_blt(__nm_bsub(t_1086.clone(), t_1084.clone()), t_1085.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1087 = (((__nm_btos(t_1084.clone())) as u64)).wrapping_add(((__nm_btos(t_1085.clone())) as u64));
if ((((((__nm_sbound(&*{t_1083.clone()}, ((__nm_btos(t_1084.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1083.clone()}, t_1087)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1088 = __nm_sslice(&*{t_1083}, ((__nm_btos(t_1084)) as u64), ((__nm_btos(t_1085)) as u64));
t_1089 = __nm_cat(t_1078, &*{t_1088});
t_1090 = Big::S(9i64);
t_1091 = Big::S(36i64);
t_1092 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1090.clone(), Big::S(0i64))) | (((__nm_blt(t_1091.clone(), Big::S(0i64))) | (((__nm_blt(t_1092.clone(), t_1090.clone())) | (__nm_blt(__nm_bsub(t_1092.clone(), t_1090.clone()), t_1091.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1093 = (((__nm_btos(t_1090.clone())) as u64)).wrapping_add(((__nm_btos(t_1091.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1090.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1093)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1094 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1090)) as u64), ((__nm_btos(t_1091)) as u64));
t_1095 = Big::S(14i64);
t_1096 = Big::S(4i64);
t_1097 = __nm_bofu(((__nm_sblen(&*{t_1094.clone()})) as u128));
if (((__nm_blt(t_1095.clone(), Big::S(0i64))) | (((__nm_blt(t_1096.clone(), Big::S(0i64))) | (((__nm_blt(t_1097.clone(), t_1095.clone())) | (__nm_blt(__nm_bsub(t_1097.clone(), t_1095.clone()), t_1096.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1098 = (((__nm_btos(t_1095.clone())) as u64)).wrapping_add(((__nm_btos(t_1096.clone())) as u64));
if ((((((__nm_sbound(&*{t_1094.clone()}, ((__nm_btos(t_1095.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1094.clone()}, t_1098)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1099 = __nm_sslice(&*{t_1094}, ((__nm_btos(t_1095)) as u64), ((__nm_btos(t_1096)) as u64));
t_1100 = __nm_cat(t_1089, &*{t_1099});
t_1101 = Big::S(9i64);
t_1102 = Big::S(36i64);
t_1103 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1101.clone(), Big::S(0i64))) | (((__nm_blt(t_1102.clone(), Big::S(0i64))) | (((__nm_blt(t_1103.clone(), t_1101.clone())) | (__nm_blt(__nm_bsub(t_1103.clone(), t_1101.clone()), t_1102.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1104 = (((__nm_btos(t_1101.clone())) as u64)).wrapping_add(((__nm_btos(t_1102.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1101.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1104)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1105 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1101)) as u64), ((__nm_btos(t_1102)) as u64));
t_1106 = Big::S(19i64);
t_1107 = Big::S(4i64);
t_1108 = __nm_bofu(((__nm_sblen(&*{t_1105.clone()})) as u128));
if (((__nm_blt(t_1106.clone(), Big::S(0i64))) | (((__nm_blt(t_1107.clone(), Big::S(0i64))) | (((__nm_blt(t_1108.clone(), t_1106.clone())) | (__nm_blt(__nm_bsub(t_1108.clone(), t_1106.clone()), t_1107.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1109 = (((__nm_btos(t_1106.clone())) as u64)).wrapping_add(((__nm_btos(t_1107.clone())) as u64));
if ((((((__nm_sbound(&*{t_1105.clone()}, ((__nm_btos(t_1106.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1105.clone()}, t_1109)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1110 = __nm_sslice(&*{t_1105}, ((__nm_btos(t_1106)) as u64), ((__nm_btos(t_1107)) as u64));
t_1111 = __nm_cat(t_1100, &*{t_1110});
t_1112 = Big::S(9i64);
t_1113 = Big::S(36i64);
t_1114 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1112.clone(), Big::S(0i64))) | (((__nm_blt(t_1113.clone(), Big::S(0i64))) | (((__nm_blt(t_1114.clone(), t_1112.clone())) | (__nm_blt(__nm_bsub(t_1114.clone(), t_1112.clone()), t_1113.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1115 = (((__nm_btos(t_1112.clone())) as u64)).wrapping_add(((__nm_btos(t_1113.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1112.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1115)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1116 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1112)) as u64), ((__nm_btos(t_1113)) as u64));
t_1117 = Big::S(24i64);
t_1118 = Big::S(12i64);
t_1119 = __nm_bofu(((__nm_sblen(&*{t_1116.clone()})) as u128));
if (((__nm_blt(t_1117.clone(), Big::S(0i64))) | (((__nm_blt(t_1118.clone(), Big::S(0i64))) | (((__nm_blt(t_1119.clone(), t_1117.clone())) | (__nm_blt(__nm_bsub(t_1119.clone(), t_1117.clone()), t_1118.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1120 = (((__nm_btos(t_1117.clone())) as u64)).wrapping_add(((__nm_btos(t_1118.clone())) as u64));
if ((((((__nm_sbound(&*{t_1116.clone()}, ((__nm_btos(t_1117.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1116.clone()}, t_1120)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1121 = __nm_sslice(&*{t_1116}, ((__nm_btos(t_1117)) as u64), ((__nm_btos(t_1118)) as u64));
t_1122 = __nm_cat(t_1111, &*{t_1121});
t_1123 = k_std_str_lower_ascii_e68674d5(t_1122);
t_1124 = Big::S(12i64);
t_1125 = Big::S(4i64);
t_1126 = __nm_bofu(((__nm_sblen(&*{t_1123.clone()})) as u128));
if (((__nm_blt(t_1124.clone(), Big::S(0i64))) | (((__nm_blt(t_1125.clone(), Big::S(0i64))) | (((__nm_blt(t_1126.clone(), t_1124.clone())) | (__nm_blt(__nm_bsub(t_1126.clone(), t_1124.clone()), t_1125.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1127 = (((__nm_btos(t_1124.clone())) as u64)).wrapping_add(((__nm_btos(t_1125.clone())) as u64));
if ((((((__nm_sbound(&*{t_1123.clone()}, ((__nm_btos(t_1124.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1123.clone()}, t_1127)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1128 = __nm_sslice(&*{t_1123}, ((__nm_btos(t_1124)) as u64), ((__nm_btos(t_1125)) as u64));
t_1129 = __nm_cat(t_1068, &*{t_1128});
t_1130 = __nm_cat(t_1129, &*{"-"});
t_1131 = Big::S(9i64);
t_1132 = Big::S(36i64);
t_1133 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1131.clone(), Big::S(0i64))) | (((__nm_blt(t_1132.clone(), Big::S(0i64))) | (((__nm_blt(t_1133.clone(), t_1131.clone())) | (__nm_blt(__nm_bsub(t_1133.clone(), t_1131.clone()), t_1132.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1134 = (((__nm_btos(t_1131.clone())) as u64)).wrapping_add(((__nm_btos(t_1132.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1131.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1134)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1135 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1131)) as u64), ((__nm_btos(t_1132)) as u64));
t_1136 = Big::S(0i64);
t_1137 = Big::S(8i64);
t_1138 = __nm_bofu(((__nm_sblen(&*{t_1135.clone()})) as u128));
if (((__nm_blt(t_1136.clone(), Big::S(0i64))) | (((__nm_blt(t_1137.clone(), Big::S(0i64))) | (((__nm_blt(t_1138.clone(), t_1136.clone())) | (__nm_blt(__nm_bsub(t_1138.clone(), t_1136.clone()), t_1137.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1139 = (((__nm_btos(t_1136.clone())) as u64)).wrapping_add(((__nm_btos(t_1137.clone())) as u64));
if ((((((__nm_sbound(&*{t_1135.clone()}, ((__nm_btos(t_1136.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1135.clone()}, t_1139)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1140 = __nm_sslice(&*{t_1135}, ((__nm_btos(t_1136)) as u64), ((__nm_btos(t_1137)) as u64));
t_1141 = Big::S(9i64);
t_1142 = Big::S(36i64);
t_1143 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1141.clone(), Big::S(0i64))) | (((__nm_blt(t_1142.clone(), Big::S(0i64))) | (((__nm_blt(t_1143.clone(), t_1141.clone())) | (__nm_blt(__nm_bsub(t_1143.clone(), t_1141.clone()), t_1142.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1144 = (((__nm_btos(t_1141.clone())) as u64)).wrapping_add(((__nm_btos(t_1142.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1141.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1144)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1145 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1141)) as u64), ((__nm_btos(t_1142)) as u64));
t_1146 = Big::S(9i64);
t_1147 = Big::S(4i64);
t_1148 = __nm_bofu(((__nm_sblen(&*{t_1145.clone()})) as u128));
if (((__nm_blt(t_1146.clone(), Big::S(0i64))) | (((__nm_blt(t_1147.clone(), Big::S(0i64))) | (((__nm_blt(t_1148.clone(), t_1146.clone())) | (__nm_blt(__nm_bsub(t_1148.clone(), t_1146.clone()), t_1147.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1149 = (((__nm_btos(t_1146.clone())) as u64)).wrapping_add(((__nm_btos(t_1147.clone())) as u64));
if ((((((__nm_sbound(&*{t_1145.clone()}, ((__nm_btos(t_1146.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1145.clone()}, t_1149)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1150 = __nm_sslice(&*{t_1145}, ((__nm_btos(t_1146)) as u64), ((__nm_btos(t_1147)) as u64));
t_1151 = __nm_cat(t_1140, &*{t_1150});
t_1152 = Big::S(9i64);
t_1153 = Big::S(36i64);
t_1154 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1152.clone(), Big::S(0i64))) | (((__nm_blt(t_1153.clone(), Big::S(0i64))) | (((__nm_blt(t_1154.clone(), t_1152.clone())) | (__nm_blt(__nm_bsub(t_1154.clone(), t_1152.clone()), t_1153.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1155 = (((__nm_btos(t_1152.clone())) as u64)).wrapping_add(((__nm_btos(t_1153.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1152.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1155)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1156 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1152)) as u64), ((__nm_btos(t_1153)) as u64));
t_1157 = Big::S(14i64);
t_1158 = Big::S(4i64);
t_1159 = __nm_bofu(((__nm_sblen(&*{t_1156.clone()})) as u128));
if (((__nm_blt(t_1157.clone(), Big::S(0i64))) | (((__nm_blt(t_1158.clone(), Big::S(0i64))) | (((__nm_blt(t_1159.clone(), t_1157.clone())) | (__nm_blt(__nm_bsub(t_1159.clone(), t_1157.clone()), t_1158.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1160 = (((__nm_btos(t_1157.clone())) as u64)).wrapping_add(((__nm_btos(t_1158.clone())) as u64));
if ((((((__nm_sbound(&*{t_1156.clone()}, ((__nm_btos(t_1157.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1156.clone()}, t_1160)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1161 = __nm_sslice(&*{t_1156}, ((__nm_btos(t_1157)) as u64), ((__nm_btos(t_1158)) as u64));
t_1162 = __nm_cat(t_1151, &*{t_1161});
t_1163 = Big::S(9i64);
t_1164 = Big::S(36i64);
t_1165 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1163.clone(), Big::S(0i64))) | (((__nm_blt(t_1164.clone(), Big::S(0i64))) | (((__nm_blt(t_1165.clone(), t_1163.clone())) | (__nm_blt(__nm_bsub(t_1165.clone(), t_1163.clone()), t_1164.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1166 = (((__nm_btos(t_1163.clone())) as u64)).wrapping_add(((__nm_btos(t_1164.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1163.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1166)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1167 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1163)) as u64), ((__nm_btos(t_1164)) as u64));
t_1168 = Big::S(19i64);
t_1169 = Big::S(4i64);
t_1170 = __nm_bofu(((__nm_sblen(&*{t_1167.clone()})) as u128));
if (((__nm_blt(t_1168.clone(), Big::S(0i64))) | (((__nm_blt(t_1169.clone(), Big::S(0i64))) | (((__nm_blt(t_1170.clone(), t_1168.clone())) | (__nm_blt(__nm_bsub(t_1170.clone(), t_1168.clone()), t_1169.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1171 = (((__nm_btos(t_1168.clone())) as u64)).wrapping_add(((__nm_btos(t_1169.clone())) as u64));
if ((((((__nm_sbound(&*{t_1167.clone()}, ((__nm_btos(t_1168.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1167.clone()}, t_1171)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1172 = __nm_sslice(&*{t_1167}, ((__nm_btos(t_1168)) as u64), ((__nm_btos(t_1169)) as u64));
t_1173 = __nm_cat(t_1162, &*{t_1172});
t_1174 = Big::S(9i64);
t_1175 = Big::S(36i64);
t_1176 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1174.clone(), Big::S(0i64))) | (((__nm_blt(t_1175.clone(), Big::S(0i64))) | (((__nm_blt(t_1176.clone(), t_1174.clone())) | (__nm_blt(__nm_bsub(t_1176.clone(), t_1174.clone()), t_1175.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1177 = (((__nm_btos(t_1174.clone())) as u64)).wrapping_add(((__nm_btos(t_1175.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1174.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1177)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1178 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1174)) as u64), ((__nm_btos(t_1175)) as u64));
t_1179 = Big::S(24i64);
t_1180 = Big::S(12i64);
t_1181 = __nm_bofu(((__nm_sblen(&*{t_1178.clone()})) as u128));
if (((__nm_blt(t_1179.clone(), Big::S(0i64))) | (((__nm_blt(t_1180.clone(), Big::S(0i64))) | (((__nm_blt(t_1181.clone(), t_1179.clone())) | (__nm_blt(__nm_bsub(t_1181.clone(), t_1179.clone()), t_1180.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1182 = (((__nm_btos(t_1179.clone())) as u64)).wrapping_add(((__nm_btos(t_1180.clone())) as u64));
if ((((((__nm_sbound(&*{t_1178.clone()}, ((__nm_btos(t_1179.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1178.clone()}, t_1182)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1183 = __nm_sslice(&*{t_1178}, ((__nm_btos(t_1179)) as u64), ((__nm_btos(t_1180)) as u64));
t_1184 = __nm_cat(t_1173, &*{t_1183});
t_1185 = k_std_str_lower_ascii_e68674d5(t_1184);
t_1186 = Big::S(16i64);
t_1187 = Big::S(4i64);
t_1188 = __nm_bofu(((__nm_sblen(&*{t_1185.clone()})) as u128));
if (((__nm_blt(t_1186.clone(), Big::S(0i64))) | (((__nm_blt(t_1187.clone(), Big::S(0i64))) | (((__nm_blt(t_1188.clone(), t_1186.clone())) | (__nm_blt(__nm_bsub(t_1188.clone(), t_1186.clone()), t_1187.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1189 = (((__nm_btos(t_1186.clone())) as u64)).wrapping_add(((__nm_btos(t_1187.clone())) as u64));
if ((((((__nm_sbound(&*{t_1185.clone()}, ((__nm_btos(t_1186.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1185.clone()}, t_1189)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1190 = __nm_sslice(&*{t_1185}, ((__nm_btos(t_1186)) as u64), ((__nm_btos(t_1187)) as u64));
t_1191 = __nm_cat(t_1130, &*{t_1190});
t_1192 = __nm_cat(t_1191, &*{"-"});
t_1193 = Big::S(9i64);
t_1194 = Big::S(36i64);
t_1195 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1193.clone(), Big::S(0i64))) | (((__nm_blt(t_1194.clone(), Big::S(0i64))) | (((__nm_blt(t_1195.clone(), t_1193.clone())) | (__nm_blt(__nm_bsub(t_1195.clone(), t_1193.clone()), t_1194.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1196 = (((__nm_btos(t_1193.clone())) as u64)).wrapping_add(((__nm_btos(t_1194.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1193.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1196)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1197 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1193)) as u64), ((__nm_btos(t_1194)) as u64));
t_1198 = Big::S(0i64);
t_1199 = Big::S(8i64);
t_1200 = __nm_bofu(((__nm_sblen(&*{t_1197.clone()})) as u128));
if (((__nm_blt(t_1198.clone(), Big::S(0i64))) | (((__nm_blt(t_1199.clone(), Big::S(0i64))) | (((__nm_blt(t_1200.clone(), t_1198.clone())) | (__nm_blt(__nm_bsub(t_1200.clone(), t_1198.clone()), t_1199.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1201 = (((__nm_btos(t_1198.clone())) as u64)).wrapping_add(((__nm_btos(t_1199.clone())) as u64));
if ((((((__nm_sbound(&*{t_1197.clone()}, ((__nm_btos(t_1198.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1197.clone()}, t_1201)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1202 = __nm_sslice(&*{t_1197}, ((__nm_btos(t_1198)) as u64), ((__nm_btos(t_1199)) as u64));
t_1203 = Big::S(9i64);
t_1204 = Big::S(36i64);
t_1205 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1203.clone(), Big::S(0i64))) | (((__nm_blt(t_1204.clone(), Big::S(0i64))) | (((__nm_blt(t_1205.clone(), t_1203.clone())) | (__nm_blt(__nm_bsub(t_1205.clone(), t_1203.clone()), t_1204.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1206 = (((__nm_btos(t_1203.clone())) as u64)).wrapping_add(((__nm_btos(t_1204.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1203.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1206)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1207 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1203)) as u64), ((__nm_btos(t_1204)) as u64));
t_1208 = Big::S(9i64);
t_1209 = Big::S(4i64);
t_1210 = __nm_bofu(((__nm_sblen(&*{t_1207.clone()})) as u128));
if (((__nm_blt(t_1208.clone(), Big::S(0i64))) | (((__nm_blt(t_1209.clone(), Big::S(0i64))) | (((__nm_blt(t_1210.clone(), t_1208.clone())) | (__nm_blt(__nm_bsub(t_1210.clone(), t_1208.clone()), t_1209.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1211 = (((__nm_btos(t_1208.clone())) as u64)).wrapping_add(((__nm_btos(t_1209.clone())) as u64));
if ((((((__nm_sbound(&*{t_1207.clone()}, ((__nm_btos(t_1208.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1207.clone()}, t_1211)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1212 = __nm_sslice(&*{t_1207}, ((__nm_btos(t_1208)) as u64), ((__nm_btos(t_1209)) as u64));
t_1213 = __nm_cat(t_1202, &*{t_1212});
t_1214 = Big::S(9i64);
t_1215 = Big::S(36i64);
t_1216 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1214.clone(), Big::S(0i64))) | (((__nm_blt(t_1215.clone(), Big::S(0i64))) | (((__nm_blt(t_1216.clone(), t_1214.clone())) | (__nm_blt(__nm_bsub(t_1216.clone(), t_1214.clone()), t_1215.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1217 = (((__nm_btos(t_1214.clone())) as u64)).wrapping_add(((__nm_btos(t_1215.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1214.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1217)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1218 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1214)) as u64), ((__nm_btos(t_1215)) as u64));
t_1219 = Big::S(14i64);
t_1220 = Big::S(4i64);
t_1221 = __nm_bofu(((__nm_sblen(&*{t_1218.clone()})) as u128));
if (((__nm_blt(t_1219.clone(), Big::S(0i64))) | (((__nm_blt(t_1220.clone(), Big::S(0i64))) | (((__nm_blt(t_1221.clone(), t_1219.clone())) | (__nm_blt(__nm_bsub(t_1221.clone(), t_1219.clone()), t_1220.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1222 = (((__nm_btos(t_1219.clone())) as u64)).wrapping_add(((__nm_btos(t_1220.clone())) as u64));
if ((((((__nm_sbound(&*{t_1218.clone()}, ((__nm_btos(t_1219.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1218.clone()}, t_1222)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1223 = __nm_sslice(&*{t_1218}, ((__nm_btos(t_1219)) as u64), ((__nm_btos(t_1220)) as u64));
t_1224 = __nm_cat(t_1213, &*{t_1223});
t_1225 = Big::S(9i64);
t_1226 = Big::S(36i64);
t_1227 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1225.clone(), Big::S(0i64))) | (((__nm_blt(t_1226.clone(), Big::S(0i64))) | (((__nm_blt(t_1227.clone(), t_1225.clone())) | (__nm_blt(__nm_bsub(t_1227.clone(), t_1225.clone()), t_1226.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1228 = (((__nm_btos(t_1225.clone())) as u64)).wrapping_add(((__nm_btos(t_1226.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1225.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1228)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1229 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1225)) as u64), ((__nm_btos(t_1226)) as u64));
t_1230 = Big::S(19i64);
t_1231 = Big::S(4i64);
t_1232 = __nm_bofu(((__nm_sblen(&*{t_1229.clone()})) as u128));
if (((__nm_blt(t_1230.clone(), Big::S(0i64))) | (((__nm_blt(t_1231.clone(), Big::S(0i64))) | (((__nm_blt(t_1232.clone(), t_1230.clone())) | (__nm_blt(__nm_bsub(t_1232.clone(), t_1230.clone()), t_1231.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1233 = (((__nm_btos(t_1230.clone())) as u64)).wrapping_add(((__nm_btos(t_1231.clone())) as u64));
if ((((((__nm_sbound(&*{t_1229.clone()}, ((__nm_btos(t_1230.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1229.clone()}, t_1233)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1234 = __nm_sslice(&*{t_1229}, ((__nm_btos(t_1230)) as u64), ((__nm_btos(t_1231)) as u64));
t_1235 = __nm_cat(t_1224, &*{t_1234});
t_1236 = Big::S(9i64);
t_1237 = Big::S(36i64);
t_1238 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1236.clone(), Big::S(0i64))) | (((__nm_blt(t_1237.clone(), Big::S(0i64))) | (((__nm_blt(t_1238.clone(), t_1236.clone())) | (__nm_blt(__nm_bsub(t_1238.clone(), t_1236.clone()), t_1237.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1239 = (((__nm_btos(t_1236.clone())) as u64)).wrapping_add(((__nm_btos(t_1237.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1236.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1239)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1240 = __nm_sslice(&*{t_11}, ((__nm_btos(t_1236)) as u64), ((__nm_btos(t_1237)) as u64));
t_1241 = Big::S(24i64);
t_1242 = Big::S(12i64);
t_1243 = __nm_bofu(((__nm_sblen(&*{t_1240.clone()})) as u128));
if (((__nm_blt(t_1241.clone(), Big::S(0i64))) | (((__nm_blt(t_1242.clone(), Big::S(0i64))) | (((__nm_blt(t_1243.clone(), t_1241.clone())) | (__nm_blt(__nm_bsub(t_1243.clone(), t_1241.clone()), t_1242.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1244 = (((__nm_btos(t_1241.clone())) as u64)).wrapping_add(((__nm_btos(t_1242.clone())) as u64));
if ((((((__nm_sbound(&*{t_1240.clone()}, ((__nm_btos(t_1241.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1240.clone()}, t_1244)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1245 = __nm_sslice(&*{t_1240}, ((__nm_btos(t_1241)) as u64), ((__nm_btos(t_1242)) as u64));
t_1246 = __nm_cat(t_1235, &*{t_1245});
t_1247 = k_std_str_lower_ascii_e68674d5(t_1246);
t_1248 = Big::S(20i64);
t_1249 = Big::S(12i64);
t_1250 = __nm_bofu(((__nm_sblen(&*{t_1247.clone()})) as u128));
if (((__nm_blt(t_1248.clone(), Big::S(0i64))) | (((__nm_blt(t_1249.clone(), Big::S(0i64))) | (((__nm_blt(t_1250.clone(), t_1248.clone())) | (__nm_blt(__nm_bsub(t_1250.clone(), t_1248.clone()), t_1249.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1251 = (((__nm_btos(t_1248.clone())) as u64)).wrapping_add(((__nm_btos(t_1249.clone())) as u64));
if ((((((__nm_sbound(&*{t_1247.clone()}, ((__nm_btos(t_1248.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1247.clone()}, t_1251)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1252 = __nm_sslice(&*{t_1247}, ((__nm_btos(t_1248)) as u64), ((__nm_btos(t_1249)) as u64));
t_1253 = __nm_cat(t_1192, &*{t_1252});
r_1254 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1253)) };
return r_1254;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o19(mut cp_1284: Tstd_Option_fc93d43d, mut cp_1317: Tstd_Option_fc93d43d, mut cp_1346: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d, mut v_1283: Tstd_Option_349df6dc) -> Tstrata_types_Result_d86f8395 {
let mut r_1315: Tstrata_types_Result_35f0b83f;
let mut r_1445: Tstrata_types_Result_d86f8395;
let mut r_1447: Tstrata_types_Result_d86f8395;
{ let __nm_s = cp_1284;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1315 = k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_1285: Arc<Vec<Arc<String>>>;
v_1285 = __f0;
r_1315 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o20(v_1285);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1315;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35f0b83f::C0(__f0) => {
let mut v_1316: Tstd_Option_e11fcfff;
v_1316 = __f0;
r_1445 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o21(cp_1317, cp_1346, a0, v_1283, v_1316);
}
__nm_Tstrata_types_Result_35f0b83f::C1(__f0) => {
let mut v_1444: Arc<String>;
v_1444 = __f0;
r_1445 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1444)) };
}
_ => {
__nm_trap();
}
}
}
r_1447 = r_1445;
return r_1447;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o2(mut t_11: Arc<String>, mut v_15: Arc<Vec<Tstrata_types_SegmentId>>) -> Tstrata_types_Result_78445723 {
let mut t_16: u8;
let mut r_1261: Tstd_Option_ac72a09a;
let mut r_1267: Tstrata_types_Result_d3421c51;
let mut r_1271: Tstrata_types_Result_78445723;
let mut r_1273: Tstrata_types_Result_78445723;
t_16 = k_std_str_is_ascii_64b7761e(t_11.clone());
if (t_16) != 0 {
r_1261 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o3(t_11.clone());
} else {
r_1261 = __nm_ce976b50b3a22bcf2();
}
{ let __nm_s = r_1261;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_1262: Arc<String>;
let mut t_1263: Arc<String>;
t_1262 = k_strata_kernel_debug_str_366768f8(t_11);
t_1263 = __nm_cat(t_1262, &*{" is not a segment id"});
r_1267 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C1(t_1263)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1264: Arc<String>;
let mut t_1265: Tstrata_types_Uuid;
let mut t_1266: Tstrata_types_SegmentId;
v_1264 = __f0;
t_1265 = Tstrata_types_Uuid { f_0: v_1264 };
t_1266 = Tstrata_types_SegmentId { f_0: t_1265 };
r_1267 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C0(t_1266)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1267;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d3421c51::C0(__f0) => {
let mut v_1268: Tstrata_types_SegmentId;
let mut t_1269: Arc<Vec<Tstrata_types_SegmentId>>;
v_1268 = __f0;
t_1269 = { let mut __t = v_15; let __v = v_1268; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1271 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_1269)) };
}
__nm_Tstrata_types_Result_d3421c51::C1(__f0) => {
let mut v_1270: Arc<String>;
v_1270 = __f0;
r_1271 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1270)) };
}
_ => {
__nm_trap();
}
}
}
r_1273 = r_1271;
return r_1273;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o20(mut v_1285: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_35f0b83f {
let mut t_1286: Big;
let mut t_1287: Big;
let mut t_1288: u8;
let mut r_1314: Tstrata_types_Result_35f0b83f;
let mut r_1315: Tstrata_types_Result_35f0b83f;
t_1286 = __nm_bofu((((v_1285.len() as u64)) as u128));
t_1287 = Big::S(0i64);
t_1288 = __nm_beq(t_1286, t_1287);
if (t_1288) != 0 {
r_1314 = k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e();
} else {
let mut t_1289: Tstrata_types_Result_eb948ebf;
let mut t_1290: Tstrata_types_Result_eb948ebf;
let mut t_1292: u64;
let mut t_1293: u64;
let mut r_1313: Tstrata_types_Result_35f0b83f;
t_1289 = k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae();
t_1290 = t_1289;
t_1292 = 0u64;
t_1293 = (v_1285.len() as u64);
'l_L_1294: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_1291: Arc<String>;
let mut r_1306: Tstrata_types_Result_eb948ebf;
if ((((t_1292) >= (t_1293)) as u8)) != 0 {
break 'l_L_1294;
} else {
}
t_1291 = v_1285[__nm_ix(t_1292)].clone();
{ let __nm_s = t_1290;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
let mut v_1295: Arc<Vec<Tstrata_types_LedgerUnit>>;
let mut t_1296: Tstrata_types_Result_46ef12a2;
let mut r_1300: Tstrata_types_Result_142d2a70;
let mut r_1304: Tstrata_types_Result_eb948ebf;
v_1295 = __f0;
t_1296 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(t_1291);
{ let __nm_s = t_1296;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
let mut v_1297: Tstrata_types_LedgerUnit;
v_1297 = __f0;
r_1300 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C0(v_1297)) };
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
let mut v_1298: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_1299: Arc<String>;
v_1298 = __f0;
t_1299 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1298);
r_1300 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(t_1299)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1300;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
let mut v_1301: Tstrata_types_LedgerUnit;
let mut t_1302: Arc<Vec<Tstrata_types_LedgerUnit>>;
v_1301 = __f0;
t_1302 = { let mut __t = v_1295; let __v = v_1301; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1304 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_1302)) };
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_1303: Arc<String>;
v_1303 = __f0;
r_1304 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1303)) };
}
_ => {
__nm_trap();
}
}
}
r_1306 = r_1304;
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
let mut v_1305: Arc<String>;
v_1305 = __f0;
r_1306 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1305)) };
}
_ => {
__nm_trap();
}
}
}
t_1290 = r_1306;
t_1292 = (t_1292).wrapping_add(1u64);
}
{ let __nm_s = t_1290;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
let mut v_1307: Arc<Vec<Tstrata_types_LedgerUnit>>;
let mut t_1308: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
let mut t_1309: Tstd_Set_518d1d98;
let mut t_1310: Arc<Vec<Tstrata_types_LedgerUnit>>;
let mut t_1311: Tstd_Option_e11fcfff;
v_1307 = __f0;
t_1308 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_1309 = k_std_set_of_array_e20b57f9_u(t_1308, v_1307);
t_1310 = k_std_set_elements_107799d0(t_1309);
t_1311 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C1(t_1310)) };
r_1313 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_1311)) };
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
let mut v_1312: Arc<String>;
v_1312 = __f0;
r_1313 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(v_1312)) };
}
_ => {
__nm_trap();
}
}
}
r_1314 = r_1313;
}
r_1315 = r_1314;
return r_1315;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o21(mut cp_1317: Tstd_Option_fc93d43d, mut cp_1346: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d, mut v_1283: Tstd_Option_349df6dc, mut v_1316: Tstd_Option_e11fcfff) -> Tstrata_types_Result_d86f8395 {
let mut r_1344: Tstrata_types_Result_b7cb754b;
let mut r_1443: Tstrata_types_Result_d86f8395;
let mut r_1445: Tstrata_types_Result_d86f8395;
{ let __nm_s = cp_1317;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1344 = k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_1318: Arc<Vec<Arc<String>>>;
v_1318 = __f0;
r_1344 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o22(v_1318);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1344;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b7cb754b::C0(__f0) => {
let mut v_1345: Tstd_Option_d074abfb;
v_1345 = __f0;
r_1443 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o23(cp_1346, a0, v_1345, v_1283, v_1316);
}
__nm_Tstrata_types_Result_b7cb754b::C1(__f0) => {
let mut v_1442: Arc<String>;
v_1442 = __f0;
r_1443 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1442)) };
}
_ => {
__nm_trap();
}
}
}
r_1445 = r_1443;
return r_1445;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o22(mut v_1318: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_b7cb754b {
let mut t_1319: Tstrata_types_Result_1842ade8;
let mut t_1320: Tstrata_types_Result_1842ade8;
let mut t_1322: u64;
let mut t_1323: u64;
let mut r_1343: Tstrata_types_Result_b7cb754b;
let mut r_1344: Tstrata_types_Result_b7cb754b;
t_1319 = k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4();
t_1320 = t_1319;
t_1322 = 0u64;
t_1323 = (v_1318.len() as u64);
'l_L_1324: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_1321: Arc<String>;
let mut r_1336: Tstrata_types_Result_1842ade8;
if ((((t_1322) >= (t_1323)) as u8)) != 0 {
break 'l_L_1324;
} else {
}
t_1321 = v_1318[__nm_ix(t_1322)].clone();
{ let __nm_s = t_1320;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
let mut v_1325: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_1326: Tstrata_types_Result_7a93bc8b;
let mut r_1330: Tstrata_types_Result_b458f903;
let mut r_1334: Tstrata_types_Result_1842ade8;
v_1325 = __f0;
t_1326 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_1321);
{ let __nm_s = t_1326;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_1327: Tstrata_types_ObjectTypeId;
v_1327 = __f0;
r_1330 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C0(v_1327)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
let mut v_1328: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_1329: Arc<String>;
v_1328 = __f0;
t_1329 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1328);
r_1330 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(t_1329)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1330;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_1331: Tstrata_types_ObjectTypeId;
let mut t_1332: Arc<Vec<Tstrata_types_ObjectTypeId>>;
v_1331 = __f0;
t_1332 = { let mut __t = v_1325; let __v = v_1331; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1334 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_1332)) };
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_1333: Arc<String>;
v_1333 = __f0;
r_1334 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1333)) };
}
_ => {
__nm_trap();
}
}
}
r_1336 = r_1334;
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
let mut v_1335: Arc<String>;
v_1335 = __f0;
r_1336 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1335)) };
}
_ => {
__nm_trap();
}
}
}
t_1320 = r_1336;
t_1322 = (t_1322).wrapping_add(1u64);
}
{ let __nm_s = t_1320;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
let mut v_1337: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_1338: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1339: Tstd_Set_ea0251ef;
let mut t_1340: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_1341: Tstd_Option_d074abfb;
v_1337 = __f0;
t_1338 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1339 = k_std_set_of_array_d9fc5f50_u(t_1338, v_1337);
t_1340 = k_std_set_elements_f0e6db89(t_1339);
t_1341 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C1(t_1340)) };
r_1343 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_1341)) };
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
let mut v_1342: Arc<String>;
v_1342 = __f0;
r_1343 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C1(v_1342)) };
}
_ => {
__nm_trap();
}
}
}
r_1344 = r_1343;
return r_1344;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o23(mut cp_1346: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d, mut v_1345: Tstd_Option_d074abfb, mut v_1283: Tstd_Option_349df6dc, mut v_1316: Tstd_Option_e11fcfff) -> Tstrata_types_Result_d86f8395 {
let mut r_1404: Tstrata_types_Result_c0ed982e;
let mut r_1441: Tstrata_types_Result_d86f8395;
let mut r_1443: Tstrata_types_Result_d86f8395;
{ let __nm_s = cp_1346;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1404 = k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_1347: Arc<Vec<Arc<String>>>;
v_1347 = __f0;
r_1404 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o24(v_1347);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1404;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c0ed982e::C0(__f0) => {
let mut v_1405: Tstd_Option_c8025b52;
v_1405 = __f0;
r_1441 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o25(a0, v_1345, v_1405, v_1283, v_1316);
}
__nm_Tstrata_types_Result_c0ed982e::C1(__f0) => {
let mut v_1440: Arc<String>;
v_1440 = __f0;
r_1441 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1440)) };
}
_ => {
__nm_trap();
}
}
}
r_1443 = r_1441;
return r_1443;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o24(mut v_1347: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_c0ed982e {
let mut t_1348: Tstrata_types_Result_35d47933;
let mut t_1349: Tstrata_types_Result_35d47933;
let mut t_1351: u64;
let mut t_1352: u64;
let mut r_1403: Tstrata_types_Result_c0ed982e;
let mut r_1404: Tstrata_types_Result_c0ed982e;
t_1348 = k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094();
t_1349 = t_1348;
t_1351 = 0u64;
t_1352 = (v_1347.len() as u64);
'l_L_1353: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_1350: Arc<String>;
let mut r_1396: Tstrata_types_Result_35d47933;
if ((((t_1351) >= (t_1352)) as u8)) != 0 {
break 'l_L_1353;
} else {
}
t_1350 = v_1347[__nm_ix(t_1351)].clone();
{ let __nm_s = t_1349;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
let mut v_1354: Arc<Vec<Tstrata_types_EventKind>>;
let mut t_1355: Tstrata_types_Result_e73f096c;
let mut r_1390: Tstrata_types_Result_e510a056;
let mut r_1394: Tstrata_types_Result_35d47933;
v_1354 = __f0;
t_1355 = k_strata_kernel_model_EventKind_new_6678b2bb(t_1350.clone());
{ let __nm_s = t_1355;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e73f096c::C0(__f0) => {
let mut v_1356: Tstrata_types_EventKind;
let mut t_1357: u8;
let mut r_1384: Tstrata_types_Result_e510a056;
v_1356 = __f0;
t_1357 = k_std_str_starts_with_27c40306_u(t_1350.clone(), __nm_t340d8d1f9b483108());
if (t_1357) != 0 {
let mut t_1358: Arc<String>;
let mut t_1359: Arc<String>;
let mut t_1360: Arc<String>;
t_1358 = k_strata_kernel_debug_str_366768f8(t_1350);
t_1359 = __nm_cat(__nm_t38bd3b52cd4a0dfa(), &*{t_1358});
t_1360 = __nm_cat(t_1359, &*{" is declared by the tenant, and the kernel has no declare-event-kind or emit-event, so no tenant kind is emitted"});
r_1384 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1360)) };
} else {
let mut t_1363: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_1364: Arc<Vec<Arc<String>>>;
let mut t_1365: u8;
let mut r_1383: Tstrata_types_Result_e510a056;
t_1363 = { let __c0 = t_1350.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_1361(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_1364 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1365 = k_std_array_any_2cbde623_u(t_1363, t_1364);
if (t_1365) != 0 {
r_1383 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C0(v_1356)) };
} else {
let mut t_1366: Arc<String>;
let mut t_1367: Arc<String>;
let mut t_1368: Arc<String>;
let mut t_1369: Arc<Vec<Arc<String>>>;
let mut t_1370: Tstd_Option_ac72a09a;
let mut t_1371: Tstd_Option_ac72a09a;
let mut t_1373: u64;
let mut t_1374: u64;
let mut r_1381: Arc<String>;
let mut t_1382: Arc<String>;
t_1366 = k_strata_kernel_debug_str_366768f8(t_1350);
t_1367 = __nm_cat(__nm_t38bd3b52cd4a0dfa(), &*{t_1366});
t_1368 = __nm_cat(t_1367, &*{" is not emitted; the kinds are "});
t_1369 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1370 = __nm_ce976b50b3a22bcf2();
t_1371 = t_1370;
t_1373 = 0u64;
t_1374 = (t_1369.len() as u64);
'l_L_1375: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_1372: Arc<String>;
let mut r_1379: Tstd_Option_ac72a09a;
if ((((t_1373) >= (t_1374)) as u8)) != 0 {
break 'l_L_1375;
} else {
}
t_1372 = t_1369[__nm_ix(t_1373)].clone();
{ let __nm_s = t_1371;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1379 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1372)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1376: Arc<String>;
let mut t_1377: Arc<String>;
let mut t_1378: Arc<String>;
v_1376 = __f0;
t_1377 = __nm_cat(v_1376, &*{", "});
t_1378 = __nm_cat(t_1377, &*{t_1372});
r_1379 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1378)) };
}
_ => {
__nm_trap();
}
}
}
t_1371 = r_1379;
t_1373 = (t_1373).wrapping_add(1u64);
}
{ let __nm_s = t_1371;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1381 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1380: Arc<String>;
v_1380 = __f0;
r_1381 = v_1380;
}
_ => {
__nm_trap();
}
}
}
t_1382 = __nm_cat(t_1368, &*{r_1381});
r_1383 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1382)) };
}
r_1384 = r_1383;
}
r_1390 = r_1384;
}
__nm_Tstrata_types_Result_e73f096c::C1(__f0) => {
let mut v_1385: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_1386: Arc<String>;
let mut t_1387: Arc<String>;
let mut t_1388: Arc<String>;
let mut t_1389: Arc<String>;
v_1385 = __f0;
t_1386 = k_strata_kernel_debug_str_366768f8(t_1350);
t_1387 = __nm_cat(t_1386, &*{" is not an event kind: "});
t_1388 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1385);
t_1389 = __nm_cat(t_1387, &*{t_1388});
r_1390 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1389)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1390;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e510a056::C0(__f0) => {
let mut v_1391: Tstrata_types_EventKind;
let mut t_1392: Arc<Vec<Tstrata_types_EventKind>>;
v_1391 = __f0;
t_1392 = { let mut __t = v_1354; let __v = v_1391; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1394 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_1392)) };
}
__nm_Tstrata_types_Result_e510a056::C1(__f0) => {
let mut v_1393: Arc<String>;
v_1393 = __f0;
r_1394 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C1(v_1393)) };
}
_ => {
__nm_trap();
}
}
}
r_1396 = r_1394;
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
let mut v_1395: Arc<String>;
v_1395 = __f0;
r_1396 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C1(v_1395)) };
}
_ => {
__nm_trap();
}
}
}
t_1349 = r_1396;
t_1351 = (t_1351).wrapping_add(1u64);
}
{ let __nm_s = t_1349;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
let mut v_1397: Arc<Vec<Tstrata_types_EventKind>>;
let mut t_1398: Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>;
let mut t_1399: Tstd_Set_e3297a79;
let mut t_1400: Arc<Vec<Tstrata_types_EventKind>>;
let mut t_1401: Tstd_Option_c8025b52;
v_1397 = __f0;
t_1398 = { (Arc::new(move |_a0: Tstrata_types_EventKind| -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering> { k_strata_types_EventKind_cmp_9d83016f(_a0) }) as Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>) };
t_1399 = k_std_set_of_array_3ee1c7aa_u(t_1398, v_1397);
t_1400 = k_std_set_elements_0b8e40ca(t_1399);
t_1401 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C1(t_1400)) };
r_1403 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_1401)) };
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
let mut v_1402: Arc<String>;
v_1402 = __f0;
r_1403 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C1(v_1402)) };
}
_ => {
__nm_trap();
}
}
}
r_1404 = r_1403;
return r_1404;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o25(mut a0: Tstd_Option_fc93d43d, mut v_1345: Tstd_Option_d074abfb, mut v_1405: Tstd_Option_c8025b52, mut v_1283: Tstd_Option_349df6dc, mut v_1316: Tstd_Option_e11fcfff) -> Tstrata_types_Result_d86f8395 {
let mut r_1435: Tstrata_types_Result_ec18d034;
let mut r_1439: Tstrata_types_Result_d86f8395;
let mut r_1441: Tstrata_types_Result_d86f8395;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1435 = k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_1406: Arc<Vec<Arc<String>>>;
let mut t_1407: Tstrata_types_Result_e190b6db;
let mut t_1408: Tstrata_types_Result_e190b6db;
let mut t_1410: u64;
let mut t_1411: u64;
let mut r_1434: Tstrata_types_Result_ec18d034;
v_1406 = __f0;
t_1407 = k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7();
t_1408 = t_1407;
t_1410 = 0u64;
t_1411 = (v_1406.len() as u64);
'l_L_1412: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_1409: Arc<String>;
let mut r_1427: Tstrata_types_Result_e190b6db;
if ((((t_1410) >= (t_1411)) as u8)) != 0 {
break 'l_L_1412;
} else {
}
t_1409 = v_1406[__nm_ix(t_1410)].clone();
{ let __nm_s = t_1408;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_1413: Arc<Vec<Arc<String>>>;
let mut t_1414: Big;
let mut t_1415: Big;
let mut t_1416: u8;
let mut t_1417: Big;
let mut t_1418: Big;
let mut t_1419: u8;
let mut t_1420: u8;
let mut r_1421: Tstrata_types_Result_bf59562b;
let mut r_1425: Tstrata_types_Result_e190b6db;
v_1413 = __f0;
t_1414 = k_std_str_char_len_96e96389(t_1409.clone());
t_1415 = Big::S(0i64);
t_1416 = __nm_beq(t_1414, t_1415);
t_1417 = Big::S(96i64);
t_1418 = k_std_str_char_len_96e96389(t_1409.clone());
t_1419 = __nm_blt(t_1417, t_1418);
t_1420 = ((t_1416) | (t_1419));
if (t_1420) != 0 {
r_1421 = k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16();
} else {
r_1421 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1409)) };
}
{ let __nm_s = r_1421;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1422: Arc<String>;
let mut t_1423: Arc<Vec<Arc<String>>>;
v_1422 = __f0;
t_1423 = { let mut __t = v_1413; let __v = v_1422; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1425 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_1423)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_1424: Arc<String>;
v_1424 = __f0;
r_1425 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1424)) };
}
_ => {
__nm_trap();
}
}
}
r_1427 = r_1425;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_1426: Arc<String>;
v_1426 = __f0;
r_1427 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1426)) };
}
_ => {
__nm_trap();
}
}
}
t_1408 = r_1427;
t_1410 = (t_1410).wrapping_add(1u64);
}
{ let __nm_s = t_1408;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_1428: Arc<Vec<Arc<String>>>;
let mut t_1429: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1430: Tstd_Set_284063f7;
let mut t_1431: Arc<Vec<Arc<String>>>;
let mut t_1432: Tstd_Option_fc93d43d;
v_1428 = __f0;
t_1429 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1430 = k_std_set_of_array_7ceb5b19_u(t_1429, v_1428);
t_1431 = k_std_set_elements_d9bfcab4(t_1430);
t_1432 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_1431)) };
r_1434 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_1432)) };
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_1433: Arc<String>;
v_1433 = __f0;
r_1434 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C1(v_1433)) };
}
_ => {
__nm_trap();
}
}
}
r_1435 = r_1434;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1435;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ec18d034::C0(__f0) => {
let mut v_1436: Tstd_Option_fc93d43d;
let mut t_1437: Tstrata_types_Selector;
v_1436 = __f0;
t_1437 = Tstrata_types_Selector { f_0: v_1345, f_1: v_1405, f_2: v_1283, f_3: v_1316, f_4: v_1436 };
r_1439 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C0(t_1437)) };
}
__nm_Tstrata_types_Result_ec18d034::C1(__f0) => {
let mut v_1438: Arc<String>;
v_1438 = __f0;
r_1439 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1438)) };
}
_ => {
__nm_trap();
}
}
}
r_1441 = r_1439;
return r_1441;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o3(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut r_1260: Tstd_Option_ac72a09a;
let mut r_1261: Tstd_Option_ac72a09a;
t_17 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
t_18 = Big::S(32i64);
t_19 = __nm_beq(t_17, t_18);
if (t_19) != 0 {
r_1260 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o4(t_11);
} else {
r_1260 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o5(t_11);
}
r_1261 = r_1260;
return r_1261;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o4(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_43: Arc<dyn Fn(u8) -> u8>;
let mut t_44: Arc<Vec<u8>>;
let mut t_45: u8;
let mut r_84: Tstd_Option_ac72a09a;
let mut r_1260: Tstd_Option_ac72a09a;
t_43 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_20(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_44 = k_std_str_bytes_33c0a508(t_11.clone());
t_45 = k_std_array_all_2c953a97_u(t_43, t_44);
if (t_45) != 0 {
let mut t_46: Arc<String>;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: u64;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Big;
let mut t_57: u64;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Big;
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: u64;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: u64;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: u64;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
t_46 = k_std_str_lower_ascii_e68674d5(t_11.clone());
t_47 = Big::S(0i64);
t_48 = Big::S(8i64);
t_49 = __nm_bofu(((__nm_sblen(&*{t_46.clone()})) as u128));
if (((__nm_blt(t_47.clone(), Big::S(0i64))) | (((__nm_blt(t_48.clone(), Big::S(0i64))) | (((__nm_blt(t_49.clone(), t_47.clone())) | (__nm_blt(__nm_bsub(t_49.clone(), t_47.clone()), t_48.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_50 = (((__nm_btos(t_47.clone())) as u64)).wrapping_add(((__nm_btos(t_48.clone())) as u64));
if ((((((__nm_sbound(&*{t_46.clone()}, ((__nm_btos(t_47.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_46.clone()}, t_50)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_51 = __nm_sslice(&*{t_46}, ((__nm_btos(t_47)) as u64), ((__nm_btos(t_48)) as u64));
t_52 = __nm_cat(t_51, &*{"-"});
t_53 = k_std_str_lower_ascii_e68674d5(t_11.clone());
t_54 = Big::S(8i64);
t_55 = Big::S(4i64);
t_56 = __nm_bofu(((__nm_sblen(&*{t_53.clone()})) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), t_54.clone())) | (__nm_blt(__nm_bsub(t_56.clone(), t_54.clone()), t_55.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_57 = (((__nm_btos(t_54.clone())) as u64)).wrapping_add(((__nm_btos(t_55.clone())) as u64));
if ((((((__nm_sbound(&*{t_53.clone()}, ((__nm_btos(t_54.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_53.clone()}, t_57)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_58 = __nm_sslice(&*{t_53}, ((__nm_btos(t_54)) as u64), ((__nm_btos(t_55)) as u64));
t_59 = __nm_cat(t_52, &*{t_58});
t_60 = __nm_cat(t_59, &*{"-"});
t_61 = k_std_str_lower_ascii_e68674d5(t_11.clone());
t_62 = Big::S(12i64);
t_63 = Big::S(4i64);
t_64 = __nm_bofu(((__nm_sblen(&*{t_61.clone()})) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), t_62.clone())) | (__nm_blt(__nm_bsub(t_64.clone(), t_62.clone()), t_63.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_65 = (((__nm_btos(t_62.clone())) as u64)).wrapping_add(((__nm_btos(t_63.clone())) as u64));
if ((((((__nm_sbound(&*{t_61.clone()}, ((__nm_btos(t_62.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_61.clone()}, t_65)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_66 = __nm_sslice(&*{t_61}, ((__nm_btos(t_62)) as u64), ((__nm_btos(t_63)) as u64));
t_67 = __nm_cat(t_60, &*{t_66});
t_68 = __nm_cat(t_67, &*{"-"});
t_69 = k_std_str_lower_ascii_e68674d5(t_11.clone());
t_70 = Big::S(16i64);
t_71 = Big::S(4i64);
t_72 = __nm_bofu(((__nm_sblen(&*{t_69.clone()})) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (((__nm_blt(t_71.clone(), Big::S(0i64))) | (((__nm_blt(t_72.clone(), t_70.clone())) | (__nm_blt(__nm_bsub(t_72.clone(), t_70.clone()), t_71.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_73 = (((__nm_btos(t_70.clone())) as u64)).wrapping_add(((__nm_btos(t_71.clone())) as u64));
if ((((((__nm_sbound(&*{t_69.clone()}, ((__nm_btos(t_70.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_69.clone()}, t_73)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_74 = __nm_sslice(&*{t_69}, ((__nm_btos(t_70)) as u64), ((__nm_btos(t_71)) as u64));
t_75 = __nm_cat(t_68, &*{t_74});
t_76 = __nm_cat(t_75, &*{"-"});
t_77 = k_std_str_lower_ascii_e68674d5(t_11);
t_78 = Big::S(20i64);
t_79 = Big::S(12i64);
t_80 = __nm_bofu(((__nm_sblen(&*{t_77.clone()})) as u128));
if (((__nm_blt(t_78.clone(), Big::S(0i64))) | (((__nm_blt(t_79.clone(), Big::S(0i64))) | (((__nm_blt(t_80.clone(), t_78.clone())) | (__nm_blt(__nm_bsub(t_80.clone(), t_78.clone()), t_79.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_81 = (((__nm_btos(t_78.clone())) as u64)).wrapping_add(((__nm_btos(t_79.clone())) as u64));
if ((((((__nm_sbound(&*{t_77.clone()}, ((__nm_btos(t_78.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_77.clone()}, t_81)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_82 = __nm_sslice(&*{t_77}, ((__nm_btos(t_78)) as u64), ((__nm_btos(t_79)) as u64));
t_83 = __nm_cat(t_76, &*{t_82});
r_84 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_83)) };
} else {
r_84 = __nm_ce976b50b3a22bcf2();
}
r_1260 = r_84;
return r_1260;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o5(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: u8;
let mut r_1259: Tstd_Option_ac72a09a;
let mut r_1260: Tstd_Option_ac72a09a;
t_85 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
t_86 = Big::S(36i64);
t_87 = __nm_beq(t_85, t_86);
if (t_87) != 0 {
r_1259 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o6(t_11);
} else {
r_1259 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o9(t_11);
}
r_1260 = r_1259;
return r_1260;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o6(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: u8;
let mut t_91: Big;
let mut t_92: Big;
let mut t_93: u8;
let mut t_94: Big;
let mut t_95: Big;
let mut t_96: u8;
let mut t_97: Big;
let mut t_98: Big;
let mut t_99: u8;
let mut t_100: u8;
let mut t_101: Big;
let mut t_102: Big;
let mut t_103: u8;
let mut t_104: Big;
let mut t_105: Big;
let mut t_106: u8;
let mut t_107: u8;
let mut t_108: Big;
let mut t_109: Big;
let mut t_110: u8;
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: u8;
let mut t_114: u8;
let mut r_354: Tstd_Option_ac72a09a;
let mut r_1259: Tstd_Option_ac72a09a;
t_88 = Big::S(8i64);
t_89 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_88.clone(), Big::S(0i64))) | (__nm_ble(t_89, t_88.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_90 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_88)) as u64));
t_91 = __nm_bofu(((t_90) as u128));
t_92 = Big::S(45i64);
t_93 = __nm_beq(t_91, t_92);
t_94 = Big::S(13i64);
t_95 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_94.clone(), Big::S(0i64))) | (__nm_ble(t_95, t_94.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_96 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_94)) as u64));
t_97 = __nm_bofu(((t_96) as u128));
t_98 = Big::S(45i64);
t_99 = __nm_beq(t_97, t_98);
t_100 = ((t_93) & (t_99));
t_101 = Big::S(18i64);
t_102 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_101.clone(), Big::S(0i64))) | (__nm_ble(t_102, t_101.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_103 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_101)) as u64));
t_104 = __nm_bofu(((t_103) as u128));
t_105 = Big::S(45i64);
t_106 = __nm_beq(t_104, t_105);
t_107 = ((t_100) & (t_106));
t_108 = Big::S(23i64);
t_109 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_108.clone(), Big::S(0i64))) | (__nm_ble(t_109, t_108.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_110 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_108)) as u64));
t_111 = __nm_bofu(((t_110) as u128));
t_112 = Big::S(45i64);
t_113 = __nm_beq(t_111, t_112);
t_114 = ((t_107) & (t_113));
if (t_114) != 0 {
r_354 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o7(t_11);
} else {
r_354 = __nm_ce976b50b3a22bcf2();
}
r_1259 = r_354;
return r_1259;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o7(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_138: Arc<dyn Fn(u8) -> u8>;
let mut t_139: Big;
let mut t_140: Big;
let mut t_141: Big;
let mut t_142: u64;
let mut t_143: Arc<String>;
let mut t_144: Big;
let mut t_145: Big;
let mut t_146: Big;
let mut t_147: u64;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Big;
let mut t_151: Big;
let mut t_152: Big;
let mut t_153: u64;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: Big;
let mut t_159: u64;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Big;
let mut t_163: Big;
let mut t_164: Big;
let mut t_165: u64;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
let mut t_168: Arc<Vec<u8>>;
let mut t_169: u8;
let mut r_353: Tstd_Option_ac72a09a;
let mut r_354: Tstd_Option_ac72a09a;
t_138 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_115(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_139 = Big::S(0i64);
t_140 = Big::S(8i64);
t_141 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_139.clone(), Big::S(0i64))) | (((__nm_blt(t_140.clone(), Big::S(0i64))) | (((__nm_blt(t_141.clone(), t_139.clone())) | (__nm_blt(__nm_bsub(t_141.clone(), t_139.clone()), t_140.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_142 = (((__nm_btos(t_139.clone())) as u64)).wrapping_add(((__nm_btos(t_140.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_139.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_142)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_143 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_139)) as u64), ((__nm_btos(t_140)) as u64));
t_144 = Big::S(9i64);
t_145 = Big::S(4i64);
t_146 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_144.clone(), Big::S(0i64))) | (((__nm_blt(t_145.clone(), Big::S(0i64))) | (((__nm_blt(t_146.clone(), t_144.clone())) | (__nm_blt(__nm_bsub(t_146.clone(), t_144.clone()), t_145.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_147 = (((__nm_btos(t_144.clone())) as u64)).wrapping_add(((__nm_btos(t_145.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_144.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_147)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_148 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_144)) as u64), ((__nm_btos(t_145)) as u64));
t_149 = __nm_cat(t_143, &*{t_148});
t_150 = Big::S(14i64);
t_151 = Big::S(4i64);
t_152 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_150.clone(), Big::S(0i64))) | (((__nm_blt(t_151.clone(), Big::S(0i64))) | (((__nm_blt(t_152.clone(), t_150.clone())) | (__nm_blt(__nm_bsub(t_152.clone(), t_150.clone()), t_151.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_153 = (((__nm_btos(t_150.clone())) as u64)).wrapping_add(((__nm_btos(t_151.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_150.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_153)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_154 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_150)) as u64), ((__nm_btos(t_151)) as u64));
t_155 = __nm_cat(t_149, &*{t_154});
t_156 = Big::S(19i64);
t_157 = Big::S(4i64);
t_158 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_156.clone(), Big::S(0i64))) | (((__nm_blt(t_157.clone(), Big::S(0i64))) | (((__nm_blt(t_158.clone(), t_156.clone())) | (__nm_blt(__nm_bsub(t_158.clone(), t_156.clone()), t_157.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_159 = (((__nm_btos(t_156.clone())) as u64)).wrapping_add(((__nm_btos(t_157.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_156.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_159)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_160 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_156)) as u64), ((__nm_btos(t_157)) as u64));
t_161 = __nm_cat(t_155, &*{t_160});
t_162 = Big::S(24i64);
t_163 = Big::S(12i64);
t_164 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_162.clone(), Big::S(0i64))) | (((__nm_blt(t_163.clone(), Big::S(0i64))) | (((__nm_blt(t_164.clone(), t_162.clone())) | (__nm_blt(__nm_bsub(t_164.clone(), t_162.clone()), t_163.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_165 = (((__nm_btos(t_162.clone())) as u64)).wrapping_add(((__nm_btos(t_163.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_162.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_165)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_166 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_162)) as u64), ((__nm_btos(t_163)) as u64));
t_167 = __nm_cat(t_161, &*{t_166});
t_168 = k_std_str_bytes_33c0a508(t_167);
t_169 = k_std_array_all_2c953a97_u(t_138, t_168);
if (t_169) != 0 {
r_353 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o8(t_11);
} else {
r_353 = __nm_ce976b50b3a22bcf2();
}
r_354 = r_353;
return r_354;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o8(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_170: Big;
let mut t_171: Big;
let mut t_172: Big;
let mut t_173: u64;
let mut t_174: Arc<String>;
let mut t_175: Big;
let mut t_176: Big;
let mut t_177: Big;
let mut t_178: u64;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Big;
let mut t_182: Big;
let mut t_183: Big;
let mut t_184: u64;
let mut t_185: Arc<String>;
let mut t_186: Arc<String>;
let mut t_187: Big;
let mut t_188: Big;
let mut t_189: Big;
let mut t_190: u64;
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
let mut t_193: Big;
let mut t_194: Big;
let mut t_195: Big;
let mut t_196: u64;
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Big;
let mut t_201: Big;
let mut t_202: Big;
let mut t_203: u64;
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Big;
let mut t_207: Big;
let mut t_208: Big;
let mut t_209: u64;
let mut t_210: Arc<String>;
let mut t_211: Big;
let mut t_212: Big;
let mut t_213: Big;
let mut t_214: u64;
let mut t_215: Arc<String>;
let mut t_216: Arc<String>;
let mut t_217: Big;
let mut t_218: Big;
let mut t_219: Big;
let mut t_220: u64;
let mut t_221: Arc<String>;
let mut t_222: Arc<String>;
let mut t_223: Big;
let mut t_224: Big;
let mut t_225: Big;
let mut t_226: u64;
let mut t_227: Arc<String>;
let mut t_228: Arc<String>;
let mut t_229: Big;
let mut t_230: Big;
let mut t_231: Big;
let mut t_232: u64;
let mut t_233: Arc<String>;
let mut t_234: Arc<String>;
let mut t_235: Arc<String>;
let mut t_236: Big;
let mut t_237: Big;
let mut t_238: Big;
let mut t_239: u64;
let mut t_240: Arc<String>;
let mut t_241: Arc<String>;
let mut t_242: Arc<String>;
let mut t_243: Big;
let mut t_244: Big;
let mut t_245: Big;
let mut t_246: u64;
let mut t_247: Arc<String>;
let mut t_248: Big;
let mut t_249: Big;
let mut t_250: Big;
let mut t_251: u64;
let mut t_252: Arc<String>;
let mut t_253: Arc<String>;
let mut t_254: Big;
let mut t_255: Big;
let mut t_256: Big;
let mut t_257: u64;
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
let mut t_260: Big;
let mut t_261: Big;
let mut t_262: Big;
let mut t_263: u64;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut t_266: Big;
let mut t_267: Big;
let mut t_268: Big;
let mut t_269: u64;
let mut t_270: Arc<String>;
let mut t_271: Arc<String>;
let mut t_272: Arc<String>;
let mut t_273: Big;
let mut t_274: Big;
let mut t_275: Big;
let mut t_276: u64;
let mut t_277: Arc<String>;
let mut t_278: Arc<String>;
let mut t_279: Arc<String>;
let mut t_280: Big;
let mut t_281: Big;
let mut t_282: Big;
let mut t_283: u64;
let mut t_284: Arc<String>;
let mut t_285: Big;
let mut t_286: Big;
let mut t_287: Big;
let mut t_288: u64;
let mut t_289: Arc<String>;
let mut t_290: Arc<String>;
let mut t_291: Big;
let mut t_292: Big;
let mut t_293: Big;
let mut t_294: u64;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut t_297: Big;
let mut t_298: Big;
let mut t_299: Big;
let mut t_300: u64;
let mut t_301: Arc<String>;
let mut t_302: Arc<String>;
let mut t_303: Big;
let mut t_304: Big;
let mut t_305: Big;
let mut t_306: u64;
let mut t_307: Arc<String>;
let mut t_308: Arc<String>;
let mut t_309: Arc<String>;
let mut t_310: Big;
let mut t_311: Big;
let mut t_312: Big;
let mut t_313: u64;
let mut t_314: Arc<String>;
let mut t_315: Arc<String>;
let mut t_316: Arc<String>;
let mut t_317: Big;
let mut t_318: Big;
let mut t_319: Big;
let mut t_320: u64;
let mut t_321: Arc<String>;
let mut t_322: Big;
let mut t_323: Big;
let mut t_324: Big;
let mut t_325: u64;
let mut t_326: Arc<String>;
let mut t_327: Arc<String>;
let mut t_328: Big;
let mut t_329: Big;
let mut t_330: Big;
let mut t_331: u64;
let mut t_332: Arc<String>;
let mut t_333: Arc<String>;
let mut t_334: Big;
let mut t_335: Big;
let mut t_336: Big;
let mut t_337: u64;
let mut t_338: Arc<String>;
let mut t_339: Arc<String>;
let mut t_340: Big;
let mut t_341: Big;
let mut t_342: Big;
let mut t_343: u64;
let mut t_344: Arc<String>;
let mut t_345: Arc<String>;
let mut t_346: Arc<String>;
let mut t_347: Big;
let mut t_348: Big;
let mut t_349: Big;
let mut t_350: u64;
let mut t_351: Arc<String>;
let mut t_352: Arc<String>;
let mut r_353: Tstd_Option_ac72a09a;
t_170 = Big::S(0i64);
t_171 = Big::S(8i64);
t_172 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_170.clone(), Big::S(0i64))) | (((__nm_blt(t_171.clone(), Big::S(0i64))) | (((__nm_blt(t_172.clone(), t_170.clone())) | (__nm_blt(__nm_bsub(t_172.clone(), t_170.clone()), t_171.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_173 = (((__nm_btos(t_170.clone())) as u64)).wrapping_add(((__nm_btos(t_171.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_170.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_173)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_174 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_170)) as u64), ((__nm_btos(t_171)) as u64));
t_175 = Big::S(9i64);
t_176 = Big::S(4i64);
t_177 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_175.clone(), Big::S(0i64))) | (((__nm_blt(t_176.clone(), Big::S(0i64))) | (((__nm_blt(t_177.clone(), t_175.clone())) | (__nm_blt(__nm_bsub(t_177.clone(), t_175.clone()), t_176.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_178 = (((__nm_btos(t_175.clone())) as u64)).wrapping_add(((__nm_btos(t_176.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_175.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_178)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_179 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_175)) as u64), ((__nm_btos(t_176)) as u64));
t_180 = __nm_cat(t_174, &*{t_179});
t_181 = Big::S(14i64);
t_182 = Big::S(4i64);
t_183 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_181.clone(), Big::S(0i64))) | (((__nm_blt(t_182.clone(), Big::S(0i64))) | (((__nm_blt(t_183.clone(), t_181.clone())) | (__nm_blt(__nm_bsub(t_183.clone(), t_181.clone()), t_182.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_184 = (((__nm_btos(t_181.clone())) as u64)).wrapping_add(((__nm_btos(t_182.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_181.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_184)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_185 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_181)) as u64), ((__nm_btos(t_182)) as u64));
t_186 = __nm_cat(t_180, &*{t_185});
t_187 = Big::S(19i64);
t_188 = Big::S(4i64);
t_189 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_187.clone(), Big::S(0i64))) | (((__nm_blt(t_188.clone(), Big::S(0i64))) | (((__nm_blt(t_189.clone(), t_187.clone())) | (__nm_blt(__nm_bsub(t_189.clone(), t_187.clone()), t_188.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_190 = (((__nm_btos(t_187.clone())) as u64)).wrapping_add(((__nm_btos(t_188.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_187.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_190)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_191 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_187)) as u64), ((__nm_btos(t_188)) as u64));
t_192 = __nm_cat(t_186, &*{t_191});
t_193 = Big::S(24i64);
t_194 = Big::S(12i64);
t_195 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_193.clone(), Big::S(0i64))) | (((__nm_blt(t_194.clone(), Big::S(0i64))) | (((__nm_blt(t_195.clone(), t_193.clone())) | (__nm_blt(__nm_bsub(t_195.clone(), t_193.clone()), t_194.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_196 = (((__nm_btos(t_193.clone())) as u64)).wrapping_add(((__nm_btos(t_194.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_193.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_196)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_197 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_193)) as u64), ((__nm_btos(t_194)) as u64));
t_198 = __nm_cat(t_192, &*{t_197});
t_199 = k_std_str_lower_ascii_e68674d5(t_198);
t_200 = Big::S(0i64);
t_201 = Big::S(8i64);
t_202 = __nm_bofu(((__nm_sblen(&*{t_199.clone()})) as u128));
if (((__nm_blt(t_200.clone(), Big::S(0i64))) | (((__nm_blt(t_201.clone(), Big::S(0i64))) | (((__nm_blt(t_202.clone(), t_200.clone())) | (__nm_blt(__nm_bsub(t_202.clone(), t_200.clone()), t_201.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_203 = (((__nm_btos(t_200.clone())) as u64)).wrapping_add(((__nm_btos(t_201.clone())) as u64));
if ((((((__nm_sbound(&*{t_199.clone()}, ((__nm_btos(t_200.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_199.clone()}, t_203)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_204 = __nm_sslice(&*{t_199}, ((__nm_btos(t_200)) as u64), ((__nm_btos(t_201)) as u64));
t_205 = __nm_cat(t_204, &*{"-"});
t_206 = Big::S(0i64);
t_207 = Big::S(8i64);
t_208 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_206.clone(), Big::S(0i64))) | (((__nm_blt(t_207.clone(), Big::S(0i64))) | (((__nm_blt(t_208.clone(), t_206.clone())) | (__nm_blt(__nm_bsub(t_208.clone(), t_206.clone()), t_207.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_209 = (((__nm_btos(t_206.clone())) as u64)).wrapping_add(((__nm_btos(t_207.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_206.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_209)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_210 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_206)) as u64), ((__nm_btos(t_207)) as u64));
t_211 = Big::S(9i64);
t_212 = Big::S(4i64);
t_213 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_211.clone(), Big::S(0i64))) | (((__nm_blt(t_212.clone(), Big::S(0i64))) | (((__nm_blt(t_213.clone(), t_211.clone())) | (__nm_blt(__nm_bsub(t_213.clone(), t_211.clone()), t_212.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_214 = (((__nm_btos(t_211.clone())) as u64)).wrapping_add(((__nm_btos(t_212.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_211.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_214)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_215 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_211)) as u64), ((__nm_btos(t_212)) as u64));
t_216 = __nm_cat(t_210, &*{t_215});
t_217 = Big::S(14i64);
t_218 = Big::S(4i64);
t_219 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_217.clone(), Big::S(0i64))) | (((__nm_blt(t_218.clone(), Big::S(0i64))) | (((__nm_blt(t_219.clone(), t_217.clone())) | (__nm_blt(__nm_bsub(t_219.clone(), t_217.clone()), t_218.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_220 = (((__nm_btos(t_217.clone())) as u64)).wrapping_add(((__nm_btos(t_218.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_217.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_220)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_221 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_217)) as u64), ((__nm_btos(t_218)) as u64));
t_222 = __nm_cat(t_216, &*{t_221});
t_223 = Big::S(19i64);
t_224 = Big::S(4i64);
t_225 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_223.clone(), Big::S(0i64))) | (((__nm_blt(t_224.clone(), Big::S(0i64))) | (((__nm_blt(t_225.clone(), t_223.clone())) | (__nm_blt(__nm_bsub(t_225.clone(), t_223.clone()), t_224.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_226 = (((__nm_btos(t_223.clone())) as u64)).wrapping_add(((__nm_btos(t_224.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_223.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_226)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_227 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_223)) as u64), ((__nm_btos(t_224)) as u64));
t_228 = __nm_cat(t_222, &*{t_227});
t_229 = Big::S(24i64);
t_230 = Big::S(12i64);
t_231 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_229.clone(), Big::S(0i64))) | (((__nm_blt(t_230.clone(), Big::S(0i64))) | (((__nm_blt(t_231.clone(), t_229.clone())) | (__nm_blt(__nm_bsub(t_231.clone(), t_229.clone()), t_230.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_232 = (((__nm_btos(t_229.clone())) as u64)).wrapping_add(((__nm_btos(t_230.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_229.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_232)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_233 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_229)) as u64), ((__nm_btos(t_230)) as u64));
t_234 = __nm_cat(t_228, &*{t_233});
t_235 = k_std_str_lower_ascii_e68674d5(t_234);
t_236 = Big::S(8i64);
t_237 = Big::S(4i64);
t_238 = __nm_bofu(((__nm_sblen(&*{t_235.clone()})) as u128));
if (((__nm_blt(t_236.clone(), Big::S(0i64))) | (((__nm_blt(t_237.clone(), Big::S(0i64))) | (((__nm_blt(t_238.clone(), t_236.clone())) | (__nm_blt(__nm_bsub(t_238.clone(), t_236.clone()), t_237.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_239 = (((__nm_btos(t_236.clone())) as u64)).wrapping_add(((__nm_btos(t_237.clone())) as u64));
if ((((((__nm_sbound(&*{t_235.clone()}, ((__nm_btos(t_236.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_235.clone()}, t_239)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_240 = __nm_sslice(&*{t_235}, ((__nm_btos(t_236)) as u64), ((__nm_btos(t_237)) as u64));
t_241 = __nm_cat(t_205, &*{t_240});
t_242 = __nm_cat(t_241, &*{"-"});
t_243 = Big::S(0i64);
t_244 = Big::S(8i64);
t_245 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_243.clone(), Big::S(0i64))) | (((__nm_blt(t_244.clone(), Big::S(0i64))) | (((__nm_blt(t_245.clone(), t_243.clone())) | (__nm_blt(__nm_bsub(t_245.clone(), t_243.clone()), t_244.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_246 = (((__nm_btos(t_243.clone())) as u64)).wrapping_add(((__nm_btos(t_244.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_243.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_246)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_247 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_243)) as u64), ((__nm_btos(t_244)) as u64));
t_248 = Big::S(9i64);
t_249 = Big::S(4i64);
t_250 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_248.clone(), Big::S(0i64))) | (((__nm_blt(t_249.clone(), Big::S(0i64))) | (((__nm_blt(t_250.clone(), t_248.clone())) | (__nm_blt(__nm_bsub(t_250.clone(), t_248.clone()), t_249.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_251 = (((__nm_btos(t_248.clone())) as u64)).wrapping_add(((__nm_btos(t_249.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_248.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_251)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_252 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_248)) as u64), ((__nm_btos(t_249)) as u64));
t_253 = __nm_cat(t_247, &*{t_252});
t_254 = Big::S(14i64);
t_255 = Big::S(4i64);
t_256 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_254.clone(), Big::S(0i64))) | (((__nm_blt(t_255.clone(), Big::S(0i64))) | (((__nm_blt(t_256.clone(), t_254.clone())) | (__nm_blt(__nm_bsub(t_256.clone(), t_254.clone()), t_255.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_257 = (((__nm_btos(t_254.clone())) as u64)).wrapping_add(((__nm_btos(t_255.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_254.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_257)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_258 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_254)) as u64), ((__nm_btos(t_255)) as u64));
t_259 = __nm_cat(t_253, &*{t_258});
t_260 = Big::S(19i64);
t_261 = Big::S(4i64);
t_262 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_260.clone(), Big::S(0i64))) | (((__nm_blt(t_261.clone(), Big::S(0i64))) | (((__nm_blt(t_262.clone(), t_260.clone())) | (__nm_blt(__nm_bsub(t_262.clone(), t_260.clone()), t_261.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_263 = (((__nm_btos(t_260.clone())) as u64)).wrapping_add(((__nm_btos(t_261.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_260.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_263)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_264 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_260)) as u64), ((__nm_btos(t_261)) as u64));
t_265 = __nm_cat(t_259, &*{t_264});
t_266 = Big::S(24i64);
t_267 = Big::S(12i64);
t_268 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_266.clone(), Big::S(0i64))) | (((__nm_blt(t_267.clone(), Big::S(0i64))) | (((__nm_blt(t_268.clone(), t_266.clone())) | (__nm_blt(__nm_bsub(t_268.clone(), t_266.clone()), t_267.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_269 = (((__nm_btos(t_266.clone())) as u64)).wrapping_add(((__nm_btos(t_267.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_266.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_269)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_270 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_266)) as u64), ((__nm_btos(t_267)) as u64));
t_271 = __nm_cat(t_265, &*{t_270});
t_272 = k_std_str_lower_ascii_e68674d5(t_271);
t_273 = Big::S(12i64);
t_274 = Big::S(4i64);
t_275 = __nm_bofu(((__nm_sblen(&*{t_272.clone()})) as u128));
if (((__nm_blt(t_273.clone(), Big::S(0i64))) | (((__nm_blt(t_274.clone(), Big::S(0i64))) | (((__nm_blt(t_275.clone(), t_273.clone())) | (__nm_blt(__nm_bsub(t_275.clone(), t_273.clone()), t_274.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_276 = (((__nm_btos(t_273.clone())) as u64)).wrapping_add(((__nm_btos(t_274.clone())) as u64));
if ((((((__nm_sbound(&*{t_272.clone()}, ((__nm_btos(t_273.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_272.clone()}, t_276)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_277 = __nm_sslice(&*{t_272}, ((__nm_btos(t_273)) as u64), ((__nm_btos(t_274)) as u64));
t_278 = __nm_cat(t_242, &*{t_277});
t_279 = __nm_cat(t_278, &*{"-"});
t_280 = Big::S(0i64);
t_281 = Big::S(8i64);
t_282 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_280.clone(), Big::S(0i64))) | (((__nm_blt(t_281.clone(), Big::S(0i64))) | (((__nm_blt(t_282.clone(), t_280.clone())) | (__nm_blt(__nm_bsub(t_282.clone(), t_280.clone()), t_281.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_283 = (((__nm_btos(t_280.clone())) as u64)).wrapping_add(((__nm_btos(t_281.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_280.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_283)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_284 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_280)) as u64), ((__nm_btos(t_281)) as u64));
t_285 = Big::S(9i64);
t_286 = Big::S(4i64);
t_287 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_285.clone(), Big::S(0i64))) | (((__nm_blt(t_286.clone(), Big::S(0i64))) | (((__nm_blt(t_287.clone(), t_285.clone())) | (__nm_blt(__nm_bsub(t_287.clone(), t_285.clone()), t_286.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_288 = (((__nm_btos(t_285.clone())) as u64)).wrapping_add(((__nm_btos(t_286.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_285.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_288)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_289 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_285)) as u64), ((__nm_btos(t_286)) as u64));
t_290 = __nm_cat(t_284, &*{t_289});
t_291 = Big::S(14i64);
t_292 = Big::S(4i64);
t_293 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_291.clone(), Big::S(0i64))) | (((__nm_blt(t_292.clone(), Big::S(0i64))) | (((__nm_blt(t_293.clone(), t_291.clone())) | (__nm_blt(__nm_bsub(t_293.clone(), t_291.clone()), t_292.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_294 = (((__nm_btos(t_291.clone())) as u64)).wrapping_add(((__nm_btos(t_292.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_291.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_294)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_295 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_291)) as u64), ((__nm_btos(t_292)) as u64));
t_296 = __nm_cat(t_290, &*{t_295});
t_297 = Big::S(19i64);
t_298 = Big::S(4i64);
t_299 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_297.clone(), Big::S(0i64))) | (((__nm_blt(t_298.clone(), Big::S(0i64))) | (((__nm_blt(t_299.clone(), t_297.clone())) | (__nm_blt(__nm_bsub(t_299.clone(), t_297.clone()), t_298.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_300 = (((__nm_btos(t_297.clone())) as u64)).wrapping_add(((__nm_btos(t_298.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_297.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_300)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_301 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_297)) as u64), ((__nm_btos(t_298)) as u64));
t_302 = __nm_cat(t_296, &*{t_301});
t_303 = Big::S(24i64);
t_304 = Big::S(12i64);
t_305 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_303.clone(), Big::S(0i64))) | (((__nm_blt(t_304.clone(), Big::S(0i64))) | (((__nm_blt(t_305.clone(), t_303.clone())) | (__nm_blt(__nm_bsub(t_305.clone(), t_303.clone()), t_304.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_306 = (((__nm_btos(t_303.clone())) as u64)).wrapping_add(((__nm_btos(t_304.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_303.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_306)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_307 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_303)) as u64), ((__nm_btos(t_304)) as u64));
t_308 = __nm_cat(t_302, &*{t_307});
t_309 = k_std_str_lower_ascii_e68674d5(t_308);
t_310 = Big::S(16i64);
t_311 = Big::S(4i64);
t_312 = __nm_bofu(((__nm_sblen(&*{t_309.clone()})) as u128));
if (((__nm_blt(t_310.clone(), Big::S(0i64))) | (((__nm_blt(t_311.clone(), Big::S(0i64))) | (((__nm_blt(t_312.clone(), t_310.clone())) | (__nm_blt(__nm_bsub(t_312.clone(), t_310.clone()), t_311.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_313 = (((__nm_btos(t_310.clone())) as u64)).wrapping_add(((__nm_btos(t_311.clone())) as u64));
if ((((((__nm_sbound(&*{t_309.clone()}, ((__nm_btos(t_310.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_309.clone()}, t_313)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_314 = __nm_sslice(&*{t_309}, ((__nm_btos(t_310)) as u64), ((__nm_btos(t_311)) as u64));
t_315 = __nm_cat(t_279, &*{t_314});
t_316 = __nm_cat(t_315, &*{"-"});
t_317 = Big::S(0i64);
t_318 = Big::S(8i64);
t_319 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_317.clone(), Big::S(0i64))) | (((__nm_blt(t_318.clone(), Big::S(0i64))) | (((__nm_blt(t_319.clone(), t_317.clone())) | (__nm_blt(__nm_bsub(t_319.clone(), t_317.clone()), t_318.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_320 = (((__nm_btos(t_317.clone())) as u64)).wrapping_add(((__nm_btos(t_318.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_317.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_320)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_321 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_317)) as u64), ((__nm_btos(t_318)) as u64));
t_322 = Big::S(9i64);
t_323 = Big::S(4i64);
t_324 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_322.clone(), Big::S(0i64))) | (((__nm_blt(t_323.clone(), Big::S(0i64))) | (((__nm_blt(t_324.clone(), t_322.clone())) | (__nm_blt(__nm_bsub(t_324.clone(), t_322.clone()), t_323.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_325 = (((__nm_btos(t_322.clone())) as u64)).wrapping_add(((__nm_btos(t_323.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_322.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_325)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_326 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_322)) as u64), ((__nm_btos(t_323)) as u64));
t_327 = __nm_cat(t_321, &*{t_326});
t_328 = Big::S(14i64);
t_329 = Big::S(4i64);
t_330 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_328.clone(), Big::S(0i64))) | (((__nm_blt(t_329.clone(), Big::S(0i64))) | (((__nm_blt(t_330.clone(), t_328.clone())) | (__nm_blt(__nm_bsub(t_330.clone(), t_328.clone()), t_329.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_331 = (((__nm_btos(t_328.clone())) as u64)).wrapping_add(((__nm_btos(t_329.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_328.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_331)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_332 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_328)) as u64), ((__nm_btos(t_329)) as u64));
t_333 = __nm_cat(t_327, &*{t_332});
t_334 = Big::S(19i64);
t_335 = Big::S(4i64);
t_336 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_334.clone(), Big::S(0i64))) | (((__nm_blt(t_335.clone(), Big::S(0i64))) | (((__nm_blt(t_336.clone(), t_334.clone())) | (__nm_blt(__nm_bsub(t_336.clone(), t_334.clone()), t_335.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_337 = (((__nm_btos(t_334.clone())) as u64)).wrapping_add(((__nm_btos(t_335.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_334.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_337)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_338 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_334)) as u64), ((__nm_btos(t_335)) as u64));
t_339 = __nm_cat(t_333, &*{t_338});
t_340 = Big::S(24i64);
t_341 = Big::S(12i64);
t_342 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_340.clone(), Big::S(0i64))) | (((__nm_blt(t_341.clone(), Big::S(0i64))) | (((__nm_blt(t_342.clone(), t_340.clone())) | (__nm_blt(__nm_bsub(t_342.clone(), t_340.clone()), t_341.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_343 = (((__nm_btos(t_340.clone())) as u64)).wrapping_add(((__nm_btos(t_341.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_340.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_343)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_344 = __nm_sslice(&*{t_11}, ((__nm_btos(t_340)) as u64), ((__nm_btos(t_341)) as u64));
t_345 = __nm_cat(t_339, &*{t_344});
t_346 = k_std_str_lower_ascii_e68674d5(t_345);
t_347 = Big::S(20i64);
t_348 = Big::S(12i64);
t_349 = __nm_bofu(((__nm_sblen(&*{t_346.clone()})) as u128));
if (((__nm_blt(t_347.clone(), Big::S(0i64))) | (((__nm_blt(t_348.clone(), Big::S(0i64))) | (((__nm_blt(t_349.clone(), t_347.clone())) | (__nm_blt(__nm_bsub(t_349.clone(), t_347.clone()), t_348.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_350 = (((__nm_btos(t_347.clone())) as u64)).wrapping_add(((__nm_btos(t_348.clone())) as u64));
if ((((((__nm_sbound(&*{t_346.clone()}, ((__nm_btos(t_347.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_346.clone()}, t_350)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_351 = __nm_sslice(&*{t_346}, ((__nm_btos(t_347)) as u64), ((__nm_btos(t_348)) as u64));
t_352 = __nm_cat(t_316, &*{t_351});
r_353 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_352)) };
return r_353;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o9(mut t_11: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_355: Big;
let mut t_356: Big;
let mut t_357: u8;
let mut r_1258: Tstd_Option_ac72a09a;
let mut r_1259: Tstd_Option_ac72a09a;
t_355 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
t_356 = Big::S(38i64);
t_357 = __nm_beq(t_355, t_356);
if (t_357) != 0 {
r_1258 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o10(t_11);
} else {
r_1258 = k_strata_substrate_subscribe_Selector_from_db4326ae_l_3_o14(t_11);
}
r_1259 = r_1258;
return r_1259;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_418(mut a0: u8) -> u8 {
let mut t_419: Big;
let mut t_420: Big;
let mut t_421: u8;
let mut t_422: Big;
let mut t_423: Big;
let mut t_424: u8;
let mut t_425: u8;
let mut t_426: Big;
let mut t_427: Big;
let mut t_428: u8;
let mut t_429: Big;
let mut t_430: Big;
let mut t_431: u8;
let mut t_432: u8;
let mut t_433: u8;
let mut t_434: Big;
let mut t_435: Big;
let mut t_436: u8;
let mut t_437: Big;
let mut t_438: Big;
let mut t_439: u8;
let mut t_440: u8;
t_419 = Big::S(48i64);
t_420 = __nm_bofu(((a0) as u128));
t_421 = __nm_ble(t_419, t_420);
t_422 = __nm_bofu(((a0) as u128));
t_423 = Big::S(57i64);
t_424 = __nm_ble(t_422, t_423);
t_425 = ((t_421) & (t_424));
t_426 = Big::S(65i64);
t_427 = __nm_bofu(((a0) as u128));
t_428 = __nm_ble(t_426, t_427);
t_429 = __nm_bofu(((a0) as u128));
t_430 = Big::S(70i64);
t_431 = __nm_ble(t_429, t_430);
t_432 = ((t_428) & (t_431));
t_433 = ((t_425) | (t_432));
t_434 = Big::S(97i64);
t_435 = __nm_bofu(((a0) as u128));
t_436 = __nm_ble(t_434, t_435);
t_437 = __nm_bofu(((a0) as u128));
t_438 = Big::S(102i64);
t_439 = __nm_ble(t_437, t_438);
t_440 = ((t_436) & (t_439));
return ((t_433) | (t_440));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_866(mut a0: u8) -> u8 {
let mut t_867: Big;
let mut t_868: Big;
let mut t_869: u8;
let mut t_870: Big;
let mut t_871: Big;
let mut t_872: u8;
let mut t_873: u8;
let mut t_874: Big;
let mut t_875: Big;
let mut t_876: u8;
let mut t_877: Big;
let mut t_878: Big;
let mut t_879: u8;
let mut t_880: u8;
let mut t_881: u8;
let mut t_882: Big;
let mut t_883: Big;
let mut t_884: u8;
let mut t_885: Big;
let mut t_886: Big;
let mut t_887: u8;
let mut t_888: u8;
t_867 = Big::S(48i64);
t_868 = __nm_bofu(((a0) as u128));
t_869 = __nm_ble(t_867, t_868);
t_870 = __nm_bofu(((a0) as u128));
t_871 = Big::S(57i64);
t_872 = __nm_ble(t_870, t_871);
t_873 = ((t_869) & (t_872));
t_874 = Big::S(65i64);
t_875 = __nm_bofu(((a0) as u128));
t_876 = __nm_ble(t_874, t_875);
t_877 = __nm_bofu(((a0) as u128));
t_878 = Big::S(70i64);
t_879 = __nm_ble(t_877, t_878);
t_880 = ((t_876) & (t_879));
t_881 = ((t_873) | (t_880));
t_882 = Big::S(97i64);
t_883 = __nm_bofu(((a0) as u128));
t_884 = __nm_ble(t_882, t_883);
t_885 = __nm_bofu(((a0) as u128));
t_886 = Big::S(102i64);
t_887 = __nm_ble(t_885, t_886);
t_888 = ((t_884) & (t_887));
return ((t_881) | (t_888));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u(mut a0: Tstd_Option_fc93d43d, mut a1: Tstd_Option_fc93d43d, mut a2: Tstd_Option_fc93d43d, mut a3: Tstd_Option_fc93d43d, mut a4: Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395 {
let mut r_1277: Tstrata_types_Result_31c6ac90;
let mut r_1439: Tstrata_types_Result_d86f8395;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1277 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_0: Arc<Vec<Arc<String>>>;
v_0 = __f0;
r_1277 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o0(v_0);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1277;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_31c6ac90::C0(__f0) => {
let mut v_1278: Tstd_Option_349df6dc;
v_1278 = __f0;
r_1439 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o19(a3, a0, a1, a4, v_1278);
}
__nm_Tstrata_types_Result_31c6ac90::C1(__f0) => {
let mut v_1438: Arc<String>;
v_1438 = __f0;
r_1439 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1438)) };
}
_ => {
__nm_trap();
}
}
}
return r_1439;
}

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e__nm_init() -> Tstrata_types_Result_31c6ac90 {
return Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(__nm_t0e2370fbe60bb7ca())) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e() -> Tstrata_types_Result_31c6ac90 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e, k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79__nm_init() -> Tstrata_types_Result_1842ade8 {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeId>>;
t_0 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
return Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79() -> Tstrata_types_Result_1842ade8 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79, k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46__nm_init() -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46() -> Tstrata_types_Result_e190b6db { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46, k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5__nm_init() -> Tstrata_types_Result_ec18d034 {
let mut t_0: Tstd_Option_fc93d43d;
t_0 = __nm_c99d0c1fe876cd729();
return Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5() -> Tstrata_types_Result_ec18d034 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5, k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421__nm_init() -> Tstrata_types_Result_b7cb754b {
let mut t_0: Tstd_Option_d074abfb;
t_0 = __nm_c710eda39e9737470();
return Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421() -> Tstrata_types_Result_b7cb754b { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421, k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33__nm_init() -> Tstrata_types_Result_c0ed982e {
let mut t_0: Tstd_Option_c8025b52;
t_0 = __nm_c0e62be7bc3d08fc1();
return Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33() -> Tstrata_types_Result_c0ed982e { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33, k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4__nm_init() -> Tstrata_types_Result_35f0b83f {
let mut t_0: Tstd_Option_e11fcfff;
t_0 = __nm_ca60895f54be2a7dd();
return Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4() -> Tstrata_types_Result_35f0b83f { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4, k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6__nm_init() -> Tstrata_types_Result_eb948ebf {
let mut t_0: Arc<Vec<Tstrata_types_LedgerUnit>>;
t_0 = Arc::new(Vec::<Tstrata_types_LedgerUnit>::new());
return Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6() -> Tstrata_types_Result_eb948ebf { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6, k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f__nm_init() -> Tstrata_types_Result_78445723 {
let mut t_0: Arc<Vec<Tstrata_types_SegmentId>>;
t_0 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
return Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f() -> Tstrata_types_Result_78445723 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f, k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_tb88911514acc6a09())) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03, k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae__nm_init() -> Tstrata_types_Result_31c6ac90 {
let mut t_0: Tstd_Option_349df6dc;
t_0 = __nm_c47a052872b15098c();
return Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae() -> Tstrata_types_Result_31c6ac90 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae, k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a__nm_init() -> Tstrata_types_Result_35d47933 {
let mut t_0: Arc<Vec<Tstrata_types_EventKind>>;
t_0 = Arc::new(Vec::<Tstrata_types_EventKind>::new());
return Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a() -> Tstrata_types_Result_35d47933 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a, k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a__nm_init)) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0__nm_init() -> Tstrata_types_Result_35f0b83f {
return Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(__nm_tc1bcb656de6a1166())) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0() -> Tstrata_types_Result_35f0b83f { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0, k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0__nm_init)) }

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_110(mut a0: u8) -> u8 {
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: u8;
let mut t_114: Big;
let mut t_115: Big;
let mut t_116: u8;
let mut t_117: u8;
let mut t_118: Big;
let mut t_119: Big;
let mut t_120: u8;
let mut t_121: Big;
let mut t_122: Big;
let mut t_123: u8;
let mut t_124: u8;
let mut t_125: u8;
let mut t_126: Big;
let mut t_127: Big;
let mut t_128: u8;
let mut t_129: Big;
let mut t_130: Big;
let mut t_131: u8;
let mut t_132: u8;
t_111 = Big::S(48i64);
t_112 = __nm_bofu(((a0) as u128));
t_113 = __nm_ble(t_111, t_112);
t_114 = __nm_bofu(((a0) as u128));
t_115 = Big::S(57i64);
t_116 = __nm_ble(t_114, t_115);
t_117 = ((t_113) & (t_116));
t_118 = Big::S(65i64);
t_119 = __nm_bofu(((a0) as u128));
t_120 = __nm_ble(t_118, t_119);
t_121 = __nm_bofu(((a0) as u128));
t_122 = Big::S(70i64);
t_123 = __nm_ble(t_121, t_122);
t_124 = ((t_120) & (t_123));
t_125 = ((t_117) | (t_124));
t_126 = Big::S(97i64);
t_127 = __nm_bofu(((a0) as u128));
t_128 = __nm_ble(t_126, t_127);
t_129 = __nm_bofu(((a0) as u128));
t_130 = Big::S(102i64);
t_131 = __nm_ble(t_129, t_130);
t_132 = ((t_128) & (t_131));
return ((t_125) | (t_132));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_1353(mut cp_1354: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_1354});
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_15(mut a0: u8) -> u8 {
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: u8;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u8;
let mut t_22: u8;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut t_29: u8;
let mut t_30: u8;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: u8;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: u8;
let mut t_37: u8;
t_16 = Big::S(48i64);
t_17 = __nm_bofu(((a0) as u128));
t_18 = __nm_ble(t_16, t_17);
t_19 = __nm_bofu(((a0) as u128));
t_20 = Big::S(57i64);
t_21 = __nm_ble(t_19, t_20);
t_22 = ((t_18) & (t_21));
t_23 = Big::S(65i64);
t_24 = __nm_bofu(((a0) as u128));
t_25 = __nm_ble(t_23, t_24);
t_26 = __nm_bofu(((a0) as u128));
t_27 = Big::S(70i64);
t_28 = __nm_ble(t_26, t_27);
t_29 = ((t_25) & (t_28));
t_30 = ((t_22) | (t_29));
t_31 = Big::S(97i64);
t_32 = __nm_bofu(((a0) as u128));
t_33 = __nm_ble(t_31, t_32);
t_34 = __nm_bofu(((a0) as u128));
t_35 = Big::S(102i64);
t_36 = __nm_ble(t_34, t_35);
t_37 = ((t_33) & (t_36));
return ((t_30) | (t_37));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_413(mut a0: u8) -> u8 {
let mut t_414: Big;
let mut t_415: Big;
let mut t_416: u8;
let mut t_417: Big;
let mut t_418: Big;
let mut t_419: u8;
let mut t_420: u8;
let mut t_421: Big;
let mut t_422: Big;
let mut t_423: u8;
let mut t_424: Big;
let mut t_425: Big;
let mut t_426: u8;
let mut t_427: u8;
let mut t_428: u8;
let mut t_429: Big;
let mut t_430: Big;
let mut t_431: u8;
let mut t_432: Big;
let mut t_433: Big;
let mut t_434: u8;
let mut t_435: u8;
t_414 = Big::S(48i64);
t_415 = __nm_bofu(((a0) as u128));
t_416 = __nm_ble(t_414, t_415);
t_417 = __nm_bofu(((a0) as u128));
t_418 = Big::S(57i64);
t_419 = __nm_ble(t_417, t_418);
t_420 = ((t_416) & (t_419));
t_421 = Big::S(65i64);
t_422 = __nm_bofu(((a0) as u128));
t_423 = __nm_ble(t_421, t_422);
t_424 = __nm_bofu(((a0) as u128));
t_425 = Big::S(70i64);
t_426 = __nm_ble(t_424, t_425);
t_427 = ((t_423) & (t_426));
t_428 = ((t_420) | (t_427));
t_429 = Big::S(97i64);
t_430 = __nm_bofu(((a0) as u128));
t_431 = __nm_ble(t_429, t_430);
t_432 = __nm_bofu(((a0) as u128));
t_433 = Big::S(102i64);
t_434 = __nm_ble(t_432, t_433);
t_435 = ((t_431) & (t_434));
return ((t_428) | (t_435));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_861(mut a0: u8) -> u8 {
let mut t_862: Big;
let mut t_863: Big;
let mut t_864: u8;
let mut t_865: Big;
let mut t_866: Big;
let mut t_867: u8;
let mut t_868: u8;
let mut t_869: Big;
let mut t_870: Big;
let mut t_871: u8;
let mut t_872: Big;
let mut t_873: Big;
let mut t_874: u8;
let mut t_875: u8;
let mut t_876: u8;
let mut t_877: Big;
let mut t_878: Big;
let mut t_879: u8;
let mut t_880: Big;
let mut t_881: Big;
let mut t_882: u8;
let mut t_883: u8;
t_862 = Big::S(48i64);
t_863 = __nm_bofu(((a0) as u128));
t_864 = __nm_ble(t_862, t_863);
t_865 = __nm_bofu(((a0) as u128));
t_866 = Big::S(57i64);
t_867 = __nm_ble(t_865, t_866);
t_868 = ((t_864) & (t_867));
t_869 = Big::S(65i64);
t_870 = __nm_bofu(((a0) as u128));
t_871 = __nm_ble(t_869, t_870);
t_872 = __nm_bofu(((a0) as u128));
t_873 = Big::S(70i64);
t_874 = __nm_ble(t_872, t_873);
t_875 = ((t_871) & (t_874));
t_876 = ((t_868) | (t_875));
t_877 = Big::S(97i64);
t_878 = __nm_bofu(((a0) as u128));
t_879 = __nm_ble(t_877, t_878);
t_880 = __nm_bofu(((a0) as u128));
t_881 = Big::S(102i64);
t_882 = __nm_ble(t_880, t_881);
t_883 = ((t_879) & (t_882));
return ((t_876) | (t_883));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o0(mut v_0: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_31c6ac90 {
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_1276: Tstrata_types_Result_31c6ac90;
let mut r_1277: Tstrata_types_Result_31c6ac90;
t_1 = __nm_bofu((((v_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_1276 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e();
} else {
r_1276 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o1(v_0);
}
r_1277 = r_1276;
return r_1277;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o1(mut v_0: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_31c6ac90 {
let mut t_4: Tstrata_types_Result_78445723;
let mut t_5: Tstrata_types_Result_78445723;
let mut t_7: u64;
let mut t_8: u64;
let mut r_1275: Tstrata_types_Result_31c6ac90;
let mut r_1276: Tstrata_types_Result_31c6ac90;
t_4 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_0.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_6: Arc<String>;
let mut r_1268: Tstrata_types_Result_78445723;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_0[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_SegmentId>>;
v_10 = __f0;
r_1268 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o2(t_6, v_10);
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
let mut v_1267: Arc<String>;
v_1267 = __f0;
r_1268 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1267)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_1268;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
let mut v_1269: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_1270: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_1271: Tstd_Set_0b61d4a8;
let mut t_1272: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_1273: Tstd_Option_349df6dc;
v_1269 = __f0;
t_1270 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_1271 = k_std_set_of_array_5d69e94c_u(t_1270, v_1269);
t_1272 = k_std_set_elements_401a9c15(t_1271);
t_1273 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C1(t_1272)) };
r_1275 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_1273)) };
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
let mut v_1274: Arc<String>;
v_1274 = __f0;
r_1275 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(v_1274)) };
}
_ => {
__nm_trap();
}
}
}
r_1276 = r_1275;
return r_1276;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o10(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_353: Big;
let mut t_354: Big;
let mut t_355: u8;
let mut t_356: Big;
let mut t_357: Big;
let mut t_358: u8;
let mut t_359: Big;
let mut t_360: Big;
let mut t_361: u8;
let mut t_362: Big;
let mut t_363: Big;
let mut t_364: u8;
let mut t_365: u8;
let mut r_803: Tstd_Option_ac72a09a;
let mut r_1253: Tstd_Option_ac72a09a;
t_353 = Big::S(0i64);
t_354 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_353.clone(), Big::S(0i64))) | (__nm_ble(t_354, t_353.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_355 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_353)) as u64));
t_356 = __nm_bofu(((t_355) as u128));
t_357 = Big::S(123i64);
t_358 = __nm_beq(t_356, t_357);
t_359 = Big::S(37i64);
t_360 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_359.clone(), Big::S(0i64))) | (__nm_ble(t_360, t_359.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_361 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_359)) as u64));
t_362 = __nm_bofu(((t_361) as u128));
t_363 = Big::S(125i64);
t_364 = __nm_beq(t_362, t_363);
t_365 = ((t_358) & (t_364));
if (t_365) != 0 {
r_803 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o11(t_6);
} else {
r_803 = __nm_ce976b50b3a22bcf2();
}
r_1253 = r_803;
return r_1253;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o11(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_366: Big;
let mut t_367: Big;
let mut t_368: Big;
let mut t_369: u64;
let mut t_370: Arc<String>;
let mut t_371: Big;
let mut t_372: Big;
let mut t_373: u8;
let mut t_374: Big;
let mut t_375: Big;
let mut t_376: u8;
let mut t_377: Big;
let mut t_378: Big;
let mut t_379: Big;
let mut t_380: u64;
let mut t_381: Arc<String>;
let mut t_382: Big;
let mut t_383: Big;
let mut t_384: u8;
let mut t_385: Big;
let mut t_386: Big;
let mut t_387: u8;
let mut t_388: u8;
let mut t_389: Big;
let mut t_390: Big;
let mut t_391: Big;
let mut t_392: u64;
let mut t_393: Arc<String>;
let mut t_394: Big;
let mut t_395: Big;
let mut t_396: u8;
let mut t_397: Big;
let mut t_398: Big;
let mut t_399: u8;
let mut t_400: u8;
let mut t_401: Big;
let mut t_402: Big;
let mut t_403: Big;
let mut t_404: u64;
let mut t_405: Arc<String>;
let mut t_406: Big;
let mut t_407: Big;
let mut t_408: u8;
let mut t_409: Big;
let mut t_410: Big;
let mut t_411: u8;
let mut t_412: u8;
let mut r_802: Tstd_Option_ac72a09a;
let mut r_803: Tstd_Option_ac72a09a;
t_366 = Big::S(1i64);
t_367 = Big::S(36i64);
t_368 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_366.clone(), Big::S(0i64))) | (((__nm_blt(t_367.clone(), Big::S(0i64))) | (((__nm_blt(t_368.clone(), t_366.clone())) | (__nm_blt(__nm_bsub(t_368.clone(), t_366.clone()), t_367.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_369 = (((__nm_btos(t_366.clone())) as u64)).wrapping_add(((__nm_btos(t_367.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_366.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_369)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_370 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_366)) as u64), ((__nm_btos(t_367)) as u64));
t_371 = Big::S(8i64);
t_372 = __nm_bofu(((__nm_sblen(&*{t_370.clone()})) as u128));
if (((__nm_blt(t_371.clone(), Big::S(0i64))) | (__nm_ble(t_372, t_371.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_373 = __nm_sbat(&*{t_370}, ((__nm_btos(t_371)) as u64));
t_374 = __nm_bofu(((t_373) as u128));
t_375 = Big::S(45i64);
t_376 = __nm_beq(t_374, t_375);
t_377 = Big::S(1i64);
t_378 = Big::S(36i64);
t_379 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_377.clone(), Big::S(0i64))) | (((__nm_blt(t_378.clone(), Big::S(0i64))) | (((__nm_blt(t_379.clone(), t_377.clone())) | (__nm_blt(__nm_bsub(t_379.clone(), t_377.clone()), t_378.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_380 = (((__nm_btos(t_377.clone())) as u64)).wrapping_add(((__nm_btos(t_378.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_377.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_380)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_381 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_377)) as u64), ((__nm_btos(t_378)) as u64));
t_382 = Big::S(13i64);
t_383 = __nm_bofu(((__nm_sblen(&*{t_381.clone()})) as u128));
if (((__nm_blt(t_382.clone(), Big::S(0i64))) | (__nm_ble(t_383, t_382.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_384 = __nm_sbat(&*{t_381}, ((__nm_btos(t_382)) as u64));
t_385 = __nm_bofu(((t_384) as u128));
t_386 = Big::S(45i64);
t_387 = __nm_beq(t_385, t_386);
t_388 = ((t_376) & (t_387));
t_389 = Big::S(1i64);
t_390 = Big::S(36i64);
t_391 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_389.clone(), Big::S(0i64))) | (((__nm_blt(t_390.clone(), Big::S(0i64))) | (((__nm_blt(t_391.clone(), t_389.clone())) | (__nm_blt(__nm_bsub(t_391.clone(), t_389.clone()), t_390.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_392 = (((__nm_btos(t_389.clone())) as u64)).wrapping_add(((__nm_btos(t_390.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_389.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_392)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_393 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_389)) as u64), ((__nm_btos(t_390)) as u64));
t_394 = Big::S(18i64);
t_395 = __nm_bofu(((__nm_sblen(&*{t_393.clone()})) as u128));
if (((__nm_blt(t_394.clone(), Big::S(0i64))) | (__nm_ble(t_395, t_394.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_396 = __nm_sbat(&*{t_393}, ((__nm_btos(t_394)) as u64));
t_397 = __nm_bofu(((t_396) as u128));
t_398 = Big::S(45i64);
t_399 = __nm_beq(t_397, t_398);
t_400 = ((t_388) & (t_399));
t_401 = Big::S(1i64);
t_402 = Big::S(36i64);
t_403 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_401.clone(), Big::S(0i64))) | (((__nm_blt(t_402.clone(), Big::S(0i64))) | (((__nm_blt(t_403.clone(), t_401.clone())) | (__nm_blt(__nm_bsub(t_403.clone(), t_401.clone()), t_402.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_404 = (((__nm_btos(t_401.clone())) as u64)).wrapping_add(((__nm_btos(t_402.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_401.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_404)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_405 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_401)) as u64), ((__nm_btos(t_402)) as u64));
t_406 = Big::S(23i64);
t_407 = __nm_bofu(((__nm_sblen(&*{t_405.clone()})) as u128));
if (((__nm_blt(t_406.clone(), Big::S(0i64))) | (__nm_ble(t_407, t_406.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_408 = __nm_sbat(&*{t_405}, ((__nm_btos(t_406)) as u64));
t_409 = __nm_bofu(((t_408) as u128));
t_410 = Big::S(45i64);
t_411 = __nm_beq(t_409, t_410);
t_412 = ((t_400) & (t_411));
if (t_412) != 0 {
r_802 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o12(t_6);
} else {
r_802 = __nm_ce976b50b3a22bcf2();
}
r_803 = r_802;
return r_803;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o12(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_436: Arc<dyn Fn(u8) -> u8>;
let mut t_437: Big;
let mut t_438: Big;
let mut t_439: Big;
let mut t_440: u64;
let mut t_441: Arc<String>;
let mut t_442: Big;
let mut t_443: Big;
let mut t_444: Big;
let mut t_445: u64;
let mut t_446: Arc<String>;
let mut t_447: Big;
let mut t_448: Big;
let mut t_449: Big;
let mut t_450: u64;
let mut t_451: Arc<String>;
let mut t_452: Big;
let mut t_453: Big;
let mut t_454: Big;
let mut t_455: u64;
let mut t_456: Arc<String>;
let mut t_457: Arc<String>;
let mut t_458: Big;
let mut t_459: Big;
let mut t_460: Big;
let mut t_461: u64;
let mut t_462: Arc<String>;
let mut t_463: Big;
let mut t_464: Big;
let mut t_465: Big;
let mut t_466: u64;
let mut t_467: Arc<String>;
let mut t_468: Arc<String>;
let mut t_469: Big;
let mut t_470: Big;
let mut t_471: Big;
let mut t_472: u64;
let mut t_473: Arc<String>;
let mut t_474: Big;
let mut t_475: Big;
let mut t_476: Big;
let mut t_477: u64;
let mut t_478: Arc<String>;
let mut t_479: Arc<String>;
let mut t_480: Big;
let mut t_481: Big;
let mut t_482: Big;
let mut t_483: u64;
let mut t_484: Arc<String>;
let mut t_485: Big;
let mut t_486: Big;
let mut t_487: Big;
let mut t_488: u64;
let mut t_489: Arc<String>;
let mut t_490: Arc<String>;
let mut t_491: Arc<Vec<u8>>;
let mut t_492: u8;
let mut r_801: Tstd_Option_ac72a09a;
let mut r_802: Tstd_Option_ac72a09a;
t_436 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_413(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_437 = Big::S(1i64);
t_438 = Big::S(36i64);
t_439 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_437.clone(), Big::S(0i64))) | (((__nm_blt(t_438.clone(), Big::S(0i64))) | (((__nm_blt(t_439.clone(), t_437.clone())) | (__nm_blt(__nm_bsub(t_439.clone(), t_437.clone()), t_438.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_440 = (((__nm_btos(t_437.clone())) as u64)).wrapping_add(((__nm_btos(t_438.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_437.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_440)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_441 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_437)) as u64), ((__nm_btos(t_438)) as u64));
t_442 = Big::S(0i64);
t_443 = Big::S(8i64);
t_444 = __nm_bofu(((__nm_sblen(&*{t_441.clone()})) as u128));
if (((__nm_blt(t_442.clone(), Big::S(0i64))) | (((__nm_blt(t_443.clone(), Big::S(0i64))) | (((__nm_blt(t_444.clone(), t_442.clone())) | (__nm_blt(__nm_bsub(t_444.clone(), t_442.clone()), t_443.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_445 = (((__nm_btos(t_442.clone())) as u64)).wrapping_add(((__nm_btos(t_443.clone())) as u64));
if ((((((__nm_sbound(&*{t_441.clone()}, ((__nm_btos(t_442.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_441.clone()}, t_445)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_446 = __nm_sslice(&*{t_441}, ((__nm_btos(t_442)) as u64), ((__nm_btos(t_443)) as u64));
t_447 = Big::S(1i64);
t_448 = Big::S(36i64);
t_449 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_447.clone(), Big::S(0i64))) | (((__nm_blt(t_448.clone(), Big::S(0i64))) | (((__nm_blt(t_449.clone(), t_447.clone())) | (__nm_blt(__nm_bsub(t_449.clone(), t_447.clone()), t_448.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_450 = (((__nm_btos(t_447.clone())) as u64)).wrapping_add(((__nm_btos(t_448.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_447.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_450)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_451 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_447)) as u64), ((__nm_btos(t_448)) as u64));
t_452 = Big::S(9i64);
t_453 = Big::S(4i64);
t_454 = __nm_bofu(((__nm_sblen(&*{t_451.clone()})) as u128));
if (((__nm_blt(t_452.clone(), Big::S(0i64))) | (((__nm_blt(t_453.clone(), Big::S(0i64))) | (((__nm_blt(t_454.clone(), t_452.clone())) | (__nm_blt(__nm_bsub(t_454.clone(), t_452.clone()), t_453.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_455 = (((__nm_btos(t_452.clone())) as u64)).wrapping_add(((__nm_btos(t_453.clone())) as u64));
if ((((((__nm_sbound(&*{t_451.clone()}, ((__nm_btos(t_452.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_451.clone()}, t_455)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_456 = __nm_sslice(&*{t_451}, ((__nm_btos(t_452)) as u64), ((__nm_btos(t_453)) as u64));
t_457 = __nm_cat(t_446, &*{t_456});
t_458 = Big::S(1i64);
t_459 = Big::S(36i64);
t_460 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_458.clone(), Big::S(0i64))) | (((__nm_blt(t_459.clone(), Big::S(0i64))) | (((__nm_blt(t_460.clone(), t_458.clone())) | (__nm_blt(__nm_bsub(t_460.clone(), t_458.clone()), t_459.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_461 = (((__nm_btos(t_458.clone())) as u64)).wrapping_add(((__nm_btos(t_459.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_458.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_461)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_462 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_458)) as u64), ((__nm_btos(t_459)) as u64));
t_463 = Big::S(14i64);
t_464 = Big::S(4i64);
t_465 = __nm_bofu(((__nm_sblen(&*{t_462.clone()})) as u128));
if (((__nm_blt(t_463.clone(), Big::S(0i64))) | (((__nm_blt(t_464.clone(), Big::S(0i64))) | (((__nm_blt(t_465.clone(), t_463.clone())) | (__nm_blt(__nm_bsub(t_465.clone(), t_463.clone()), t_464.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_466 = (((__nm_btos(t_463.clone())) as u64)).wrapping_add(((__nm_btos(t_464.clone())) as u64));
if ((((((__nm_sbound(&*{t_462.clone()}, ((__nm_btos(t_463.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_462.clone()}, t_466)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_467 = __nm_sslice(&*{t_462}, ((__nm_btos(t_463)) as u64), ((__nm_btos(t_464)) as u64));
t_468 = __nm_cat(t_457, &*{t_467});
t_469 = Big::S(1i64);
t_470 = Big::S(36i64);
t_471 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_469.clone(), Big::S(0i64))) | (((__nm_blt(t_470.clone(), Big::S(0i64))) | (((__nm_blt(t_471.clone(), t_469.clone())) | (__nm_blt(__nm_bsub(t_471.clone(), t_469.clone()), t_470.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_472 = (((__nm_btos(t_469.clone())) as u64)).wrapping_add(((__nm_btos(t_470.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_469.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_472)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_473 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_469)) as u64), ((__nm_btos(t_470)) as u64));
t_474 = Big::S(19i64);
t_475 = Big::S(4i64);
t_476 = __nm_bofu(((__nm_sblen(&*{t_473.clone()})) as u128));
if (((__nm_blt(t_474.clone(), Big::S(0i64))) | (((__nm_blt(t_475.clone(), Big::S(0i64))) | (((__nm_blt(t_476.clone(), t_474.clone())) | (__nm_blt(__nm_bsub(t_476.clone(), t_474.clone()), t_475.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_477 = (((__nm_btos(t_474.clone())) as u64)).wrapping_add(((__nm_btos(t_475.clone())) as u64));
if ((((((__nm_sbound(&*{t_473.clone()}, ((__nm_btos(t_474.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_473.clone()}, t_477)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_478 = __nm_sslice(&*{t_473}, ((__nm_btos(t_474)) as u64), ((__nm_btos(t_475)) as u64));
t_479 = __nm_cat(t_468, &*{t_478});
t_480 = Big::S(1i64);
t_481 = Big::S(36i64);
t_482 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_480.clone(), Big::S(0i64))) | (((__nm_blt(t_481.clone(), Big::S(0i64))) | (((__nm_blt(t_482.clone(), t_480.clone())) | (__nm_blt(__nm_bsub(t_482.clone(), t_480.clone()), t_481.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_483 = (((__nm_btos(t_480.clone())) as u64)).wrapping_add(((__nm_btos(t_481.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_480.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_483)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_484 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_480)) as u64), ((__nm_btos(t_481)) as u64));
t_485 = Big::S(24i64);
t_486 = Big::S(12i64);
t_487 = __nm_bofu(((__nm_sblen(&*{t_484.clone()})) as u128));
if (((__nm_blt(t_485.clone(), Big::S(0i64))) | (((__nm_blt(t_486.clone(), Big::S(0i64))) | (((__nm_blt(t_487.clone(), t_485.clone())) | (__nm_blt(__nm_bsub(t_487.clone(), t_485.clone()), t_486.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_488 = (((__nm_btos(t_485.clone())) as u64)).wrapping_add(((__nm_btos(t_486.clone())) as u64));
if ((((((__nm_sbound(&*{t_484.clone()}, ((__nm_btos(t_485.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_484.clone()}, t_488)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_489 = __nm_sslice(&*{t_484}, ((__nm_btos(t_485)) as u64), ((__nm_btos(t_486)) as u64));
t_490 = __nm_cat(t_479, &*{t_489});
t_491 = k_std_str_bytes_33c0a508(t_490);
t_492 = k_std_array_all_2c953a97_u(t_436, t_491);
if (t_492) != 0 {
r_801 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o13(t_6);
} else {
r_801 = __nm_ce976b50b3a22bcf2();
}
r_802 = r_801;
return r_802;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o13(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_493: Big;
let mut t_494: Big;
let mut t_495: Big;
let mut t_496: u64;
let mut t_497: Arc<String>;
let mut t_498: Big;
let mut t_499: Big;
let mut t_500: Big;
let mut t_501: u64;
let mut t_502: Arc<String>;
let mut t_503: Big;
let mut t_504: Big;
let mut t_505: Big;
let mut t_506: u64;
let mut t_507: Arc<String>;
let mut t_508: Big;
let mut t_509: Big;
let mut t_510: Big;
let mut t_511: u64;
let mut t_512: Arc<String>;
let mut t_513: Arc<String>;
let mut t_514: Big;
let mut t_515: Big;
let mut t_516: Big;
let mut t_517: u64;
let mut t_518: Arc<String>;
let mut t_519: Big;
let mut t_520: Big;
let mut t_521: Big;
let mut t_522: u64;
let mut t_523: Arc<String>;
let mut t_524: Arc<String>;
let mut t_525: Big;
let mut t_526: Big;
let mut t_527: Big;
let mut t_528: u64;
let mut t_529: Arc<String>;
let mut t_530: Big;
let mut t_531: Big;
let mut t_532: Big;
let mut t_533: u64;
let mut t_534: Arc<String>;
let mut t_535: Arc<String>;
let mut t_536: Big;
let mut t_537: Big;
let mut t_538: Big;
let mut t_539: u64;
let mut t_540: Arc<String>;
let mut t_541: Big;
let mut t_542: Big;
let mut t_543: Big;
let mut t_544: u64;
let mut t_545: Arc<String>;
let mut t_546: Arc<String>;
let mut t_547: Arc<String>;
let mut t_548: Big;
let mut t_549: Big;
let mut t_550: Big;
let mut t_551: u64;
let mut t_552: Arc<String>;
let mut t_553: Arc<String>;
let mut t_554: Big;
let mut t_555: Big;
let mut t_556: Big;
let mut t_557: u64;
let mut t_558: Arc<String>;
let mut t_559: Big;
let mut t_560: Big;
let mut t_561: Big;
let mut t_562: u64;
let mut t_563: Arc<String>;
let mut t_564: Big;
let mut t_565: Big;
let mut t_566: Big;
let mut t_567: u64;
let mut t_568: Arc<String>;
let mut t_569: Big;
let mut t_570: Big;
let mut t_571: Big;
let mut t_572: u64;
let mut t_573: Arc<String>;
let mut t_574: Arc<String>;
let mut t_575: Big;
let mut t_576: Big;
let mut t_577: Big;
let mut t_578: u64;
let mut t_579: Arc<String>;
let mut t_580: Big;
let mut t_581: Big;
let mut t_582: Big;
let mut t_583: u64;
let mut t_584: Arc<String>;
let mut t_585: Arc<String>;
let mut t_586: Big;
let mut t_587: Big;
let mut t_588: Big;
let mut t_589: u64;
let mut t_590: Arc<String>;
let mut t_591: Big;
let mut t_592: Big;
let mut t_593: Big;
let mut t_594: u64;
let mut t_595: Arc<String>;
let mut t_596: Arc<String>;
let mut t_597: Big;
let mut t_598: Big;
let mut t_599: Big;
let mut t_600: u64;
let mut t_601: Arc<String>;
let mut t_602: Big;
let mut t_603: Big;
let mut t_604: Big;
let mut t_605: u64;
let mut t_606: Arc<String>;
let mut t_607: Arc<String>;
let mut t_608: Arc<String>;
let mut t_609: Big;
let mut t_610: Big;
let mut t_611: Big;
let mut t_612: u64;
let mut t_613: Arc<String>;
let mut t_614: Arc<String>;
let mut t_615: Arc<String>;
let mut t_616: Big;
let mut t_617: Big;
let mut t_618: Big;
let mut t_619: u64;
let mut t_620: Arc<String>;
let mut t_621: Big;
let mut t_622: Big;
let mut t_623: Big;
let mut t_624: u64;
let mut t_625: Arc<String>;
let mut t_626: Big;
let mut t_627: Big;
let mut t_628: Big;
let mut t_629: u64;
let mut t_630: Arc<String>;
let mut t_631: Big;
let mut t_632: Big;
let mut t_633: Big;
let mut t_634: u64;
let mut t_635: Arc<String>;
let mut t_636: Arc<String>;
let mut t_637: Big;
let mut t_638: Big;
let mut t_639: Big;
let mut t_640: u64;
let mut t_641: Arc<String>;
let mut t_642: Big;
let mut t_643: Big;
let mut t_644: Big;
let mut t_645: u64;
let mut t_646: Arc<String>;
let mut t_647: Arc<String>;
let mut t_648: Big;
let mut t_649: Big;
let mut t_650: Big;
let mut t_651: u64;
let mut t_652: Arc<String>;
let mut t_653: Big;
let mut t_654: Big;
let mut t_655: Big;
let mut t_656: u64;
let mut t_657: Arc<String>;
let mut t_658: Arc<String>;
let mut t_659: Big;
let mut t_660: Big;
let mut t_661: Big;
let mut t_662: u64;
let mut t_663: Arc<String>;
let mut t_664: Big;
let mut t_665: Big;
let mut t_666: Big;
let mut t_667: u64;
let mut t_668: Arc<String>;
let mut t_669: Arc<String>;
let mut t_670: Arc<String>;
let mut t_671: Big;
let mut t_672: Big;
let mut t_673: Big;
let mut t_674: u64;
let mut t_675: Arc<String>;
let mut t_676: Arc<String>;
let mut t_677: Arc<String>;
let mut t_678: Big;
let mut t_679: Big;
let mut t_680: Big;
let mut t_681: u64;
let mut t_682: Arc<String>;
let mut t_683: Big;
let mut t_684: Big;
let mut t_685: Big;
let mut t_686: u64;
let mut t_687: Arc<String>;
let mut t_688: Big;
let mut t_689: Big;
let mut t_690: Big;
let mut t_691: u64;
let mut t_692: Arc<String>;
let mut t_693: Big;
let mut t_694: Big;
let mut t_695: Big;
let mut t_696: u64;
let mut t_697: Arc<String>;
let mut t_698: Arc<String>;
let mut t_699: Big;
let mut t_700: Big;
let mut t_701: Big;
let mut t_702: u64;
let mut t_703: Arc<String>;
let mut t_704: Big;
let mut t_705: Big;
let mut t_706: Big;
let mut t_707: u64;
let mut t_708: Arc<String>;
let mut t_709: Arc<String>;
let mut t_710: Big;
let mut t_711: Big;
let mut t_712: Big;
let mut t_713: u64;
let mut t_714: Arc<String>;
let mut t_715: Big;
let mut t_716: Big;
let mut t_717: Big;
let mut t_718: u64;
let mut t_719: Arc<String>;
let mut t_720: Arc<String>;
let mut t_721: Big;
let mut t_722: Big;
let mut t_723: Big;
let mut t_724: u64;
let mut t_725: Arc<String>;
let mut t_726: Big;
let mut t_727: Big;
let mut t_728: Big;
let mut t_729: u64;
let mut t_730: Arc<String>;
let mut t_731: Arc<String>;
let mut t_732: Arc<String>;
let mut t_733: Big;
let mut t_734: Big;
let mut t_735: Big;
let mut t_736: u64;
let mut t_737: Arc<String>;
let mut t_738: Arc<String>;
let mut t_739: Arc<String>;
let mut t_740: Big;
let mut t_741: Big;
let mut t_742: Big;
let mut t_743: u64;
let mut t_744: Arc<String>;
let mut t_745: Big;
let mut t_746: Big;
let mut t_747: Big;
let mut t_748: u64;
let mut t_749: Arc<String>;
let mut t_750: Big;
let mut t_751: Big;
let mut t_752: Big;
let mut t_753: u64;
let mut t_754: Arc<String>;
let mut t_755: Big;
let mut t_756: Big;
let mut t_757: Big;
let mut t_758: u64;
let mut t_759: Arc<String>;
let mut t_760: Arc<String>;
let mut t_761: Big;
let mut t_762: Big;
let mut t_763: Big;
let mut t_764: u64;
let mut t_765: Arc<String>;
let mut t_766: Big;
let mut t_767: Big;
let mut t_768: Big;
let mut t_769: u64;
let mut t_770: Arc<String>;
let mut t_771: Arc<String>;
let mut t_772: Big;
let mut t_773: Big;
let mut t_774: Big;
let mut t_775: u64;
let mut t_776: Arc<String>;
let mut t_777: Big;
let mut t_778: Big;
let mut t_779: Big;
let mut t_780: u64;
let mut t_781: Arc<String>;
let mut t_782: Arc<String>;
let mut t_783: Big;
let mut t_784: Big;
let mut t_785: Big;
let mut t_786: u64;
let mut t_787: Arc<String>;
let mut t_788: Big;
let mut t_789: Big;
let mut t_790: Big;
let mut t_791: u64;
let mut t_792: Arc<String>;
let mut t_793: Arc<String>;
let mut t_794: Arc<String>;
let mut t_795: Big;
let mut t_796: Big;
let mut t_797: Big;
let mut t_798: u64;
let mut t_799: Arc<String>;
let mut t_800: Arc<String>;
let mut r_801: Tstd_Option_ac72a09a;
t_493 = Big::S(1i64);
t_494 = Big::S(36i64);
t_495 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_493.clone(), Big::S(0i64))) | (((__nm_blt(t_494.clone(), Big::S(0i64))) | (((__nm_blt(t_495.clone(), t_493.clone())) | (__nm_blt(__nm_bsub(t_495.clone(), t_493.clone()), t_494.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_496 = (((__nm_btos(t_493.clone())) as u64)).wrapping_add(((__nm_btos(t_494.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_493.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_496)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_497 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_493)) as u64), ((__nm_btos(t_494)) as u64));
t_498 = Big::S(0i64);
t_499 = Big::S(8i64);
t_500 = __nm_bofu(((__nm_sblen(&*{t_497.clone()})) as u128));
if (((__nm_blt(t_498.clone(), Big::S(0i64))) | (((__nm_blt(t_499.clone(), Big::S(0i64))) | (((__nm_blt(t_500.clone(), t_498.clone())) | (__nm_blt(__nm_bsub(t_500.clone(), t_498.clone()), t_499.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_501 = (((__nm_btos(t_498.clone())) as u64)).wrapping_add(((__nm_btos(t_499.clone())) as u64));
if ((((((__nm_sbound(&*{t_497.clone()}, ((__nm_btos(t_498.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_497.clone()}, t_501)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_502 = __nm_sslice(&*{t_497}, ((__nm_btos(t_498)) as u64), ((__nm_btos(t_499)) as u64));
t_503 = Big::S(1i64);
t_504 = Big::S(36i64);
t_505 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_503.clone(), Big::S(0i64))) | (((__nm_blt(t_504.clone(), Big::S(0i64))) | (((__nm_blt(t_505.clone(), t_503.clone())) | (__nm_blt(__nm_bsub(t_505.clone(), t_503.clone()), t_504.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_506 = (((__nm_btos(t_503.clone())) as u64)).wrapping_add(((__nm_btos(t_504.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_503.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_506)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_507 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_503)) as u64), ((__nm_btos(t_504)) as u64));
t_508 = Big::S(9i64);
t_509 = Big::S(4i64);
t_510 = __nm_bofu(((__nm_sblen(&*{t_507.clone()})) as u128));
if (((__nm_blt(t_508.clone(), Big::S(0i64))) | (((__nm_blt(t_509.clone(), Big::S(0i64))) | (((__nm_blt(t_510.clone(), t_508.clone())) | (__nm_blt(__nm_bsub(t_510.clone(), t_508.clone()), t_509.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_511 = (((__nm_btos(t_508.clone())) as u64)).wrapping_add(((__nm_btos(t_509.clone())) as u64));
if ((((((__nm_sbound(&*{t_507.clone()}, ((__nm_btos(t_508.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_507.clone()}, t_511)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_512 = __nm_sslice(&*{t_507}, ((__nm_btos(t_508)) as u64), ((__nm_btos(t_509)) as u64));
t_513 = __nm_cat(t_502, &*{t_512});
t_514 = Big::S(1i64);
t_515 = Big::S(36i64);
t_516 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_514.clone(), Big::S(0i64))) | (((__nm_blt(t_515.clone(), Big::S(0i64))) | (((__nm_blt(t_516.clone(), t_514.clone())) | (__nm_blt(__nm_bsub(t_516.clone(), t_514.clone()), t_515.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_517 = (((__nm_btos(t_514.clone())) as u64)).wrapping_add(((__nm_btos(t_515.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_514.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_517)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_518 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_514)) as u64), ((__nm_btos(t_515)) as u64));
t_519 = Big::S(14i64);
t_520 = Big::S(4i64);
t_521 = __nm_bofu(((__nm_sblen(&*{t_518.clone()})) as u128));
if (((__nm_blt(t_519.clone(), Big::S(0i64))) | (((__nm_blt(t_520.clone(), Big::S(0i64))) | (((__nm_blt(t_521.clone(), t_519.clone())) | (__nm_blt(__nm_bsub(t_521.clone(), t_519.clone()), t_520.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_522 = (((__nm_btos(t_519.clone())) as u64)).wrapping_add(((__nm_btos(t_520.clone())) as u64));
if ((((((__nm_sbound(&*{t_518.clone()}, ((__nm_btos(t_519.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_518.clone()}, t_522)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_523 = __nm_sslice(&*{t_518}, ((__nm_btos(t_519)) as u64), ((__nm_btos(t_520)) as u64));
t_524 = __nm_cat(t_513, &*{t_523});
t_525 = Big::S(1i64);
t_526 = Big::S(36i64);
t_527 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_525.clone(), Big::S(0i64))) | (((__nm_blt(t_526.clone(), Big::S(0i64))) | (((__nm_blt(t_527.clone(), t_525.clone())) | (__nm_blt(__nm_bsub(t_527.clone(), t_525.clone()), t_526.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_528 = (((__nm_btos(t_525.clone())) as u64)).wrapping_add(((__nm_btos(t_526.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_525.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_528)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_529 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_525)) as u64), ((__nm_btos(t_526)) as u64));
t_530 = Big::S(19i64);
t_531 = Big::S(4i64);
t_532 = __nm_bofu(((__nm_sblen(&*{t_529.clone()})) as u128));
if (((__nm_blt(t_530.clone(), Big::S(0i64))) | (((__nm_blt(t_531.clone(), Big::S(0i64))) | (((__nm_blt(t_532.clone(), t_530.clone())) | (__nm_blt(__nm_bsub(t_532.clone(), t_530.clone()), t_531.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_533 = (((__nm_btos(t_530.clone())) as u64)).wrapping_add(((__nm_btos(t_531.clone())) as u64));
if ((((((__nm_sbound(&*{t_529.clone()}, ((__nm_btos(t_530.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_529.clone()}, t_533)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_534 = __nm_sslice(&*{t_529}, ((__nm_btos(t_530)) as u64), ((__nm_btos(t_531)) as u64));
t_535 = __nm_cat(t_524, &*{t_534});
t_536 = Big::S(1i64);
t_537 = Big::S(36i64);
t_538 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_536.clone(), Big::S(0i64))) | (((__nm_blt(t_537.clone(), Big::S(0i64))) | (((__nm_blt(t_538.clone(), t_536.clone())) | (__nm_blt(__nm_bsub(t_538.clone(), t_536.clone()), t_537.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_539 = (((__nm_btos(t_536.clone())) as u64)).wrapping_add(((__nm_btos(t_537.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_536.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_539)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_540 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_536)) as u64), ((__nm_btos(t_537)) as u64));
t_541 = Big::S(24i64);
t_542 = Big::S(12i64);
t_543 = __nm_bofu(((__nm_sblen(&*{t_540.clone()})) as u128));
if (((__nm_blt(t_541.clone(), Big::S(0i64))) | (((__nm_blt(t_542.clone(), Big::S(0i64))) | (((__nm_blt(t_543.clone(), t_541.clone())) | (__nm_blt(__nm_bsub(t_543.clone(), t_541.clone()), t_542.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_544 = (((__nm_btos(t_541.clone())) as u64)).wrapping_add(((__nm_btos(t_542.clone())) as u64));
if ((((((__nm_sbound(&*{t_540.clone()}, ((__nm_btos(t_541.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_540.clone()}, t_544)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_545 = __nm_sslice(&*{t_540}, ((__nm_btos(t_541)) as u64), ((__nm_btos(t_542)) as u64));
t_546 = __nm_cat(t_535, &*{t_545});
t_547 = k_std_str_lower_ascii_e68674d5(t_546);
t_548 = Big::S(0i64);
t_549 = Big::S(8i64);
t_550 = __nm_bofu(((__nm_sblen(&*{t_547.clone()})) as u128));
if (((__nm_blt(t_548.clone(), Big::S(0i64))) | (((__nm_blt(t_549.clone(), Big::S(0i64))) | (((__nm_blt(t_550.clone(), t_548.clone())) | (__nm_blt(__nm_bsub(t_550.clone(), t_548.clone()), t_549.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_551 = (((__nm_btos(t_548.clone())) as u64)).wrapping_add(((__nm_btos(t_549.clone())) as u64));
if ((((((__nm_sbound(&*{t_547.clone()}, ((__nm_btos(t_548.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_547.clone()}, t_551)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_552 = __nm_sslice(&*{t_547}, ((__nm_btos(t_548)) as u64), ((__nm_btos(t_549)) as u64));
t_553 = __nm_cat(t_552, &*{"-"});
t_554 = Big::S(1i64);
t_555 = Big::S(36i64);
t_556 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_554.clone(), Big::S(0i64))) | (((__nm_blt(t_555.clone(), Big::S(0i64))) | (((__nm_blt(t_556.clone(), t_554.clone())) | (__nm_blt(__nm_bsub(t_556.clone(), t_554.clone()), t_555.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_557 = (((__nm_btos(t_554.clone())) as u64)).wrapping_add(((__nm_btos(t_555.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_554.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_557)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_558 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_554)) as u64), ((__nm_btos(t_555)) as u64));
t_559 = Big::S(0i64);
t_560 = Big::S(8i64);
t_561 = __nm_bofu(((__nm_sblen(&*{t_558.clone()})) as u128));
if (((__nm_blt(t_559.clone(), Big::S(0i64))) | (((__nm_blt(t_560.clone(), Big::S(0i64))) | (((__nm_blt(t_561.clone(), t_559.clone())) | (__nm_blt(__nm_bsub(t_561.clone(), t_559.clone()), t_560.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_562 = (((__nm_btos(t_559.clone())) as u64)).wrapping_add(((__nm_btos(t_560.clone())) as u64));
if ((((((__nm_sbound(&*{t_558.clone()}, ((__nm_btos(t_559.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_558.clone()}, t_562)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_563 = __nm_sslice(&*{t_558}, ((__nm_btos(t_559)) as u64), ((__nm_btos(t_560)) as u64));
t_564 = Big::S(1i64);
t_565 = Big::S(36i64);
t_566 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_564.clone(), Big::S(0i64))) | (((__nm_blt(t_565.clone(), Big::S(0i64))) | (((__nm_blt(t_566.clone(), t_564.clone())) | (__nm_blt(__nm_bsub(t_566.clone(), t_564.clone()), t_565.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_567 = (((__nm_btos(t_564.clone())) as u64)).wrapping_add(((__nm_btos(t_565.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_564.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_567)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_568 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_564)) as u64), ((__nm_btos(t_565)) as u64));
t_569 = Big::S(9i64);
t_570 = Big::S(4i64);
t_571 = __nm_bofu(((__nm_sblen(&*{t_568.clone()})) as u128));
if (((__nm_blt(t_569.clone(), Big::S(0i64))) | (((__nm_blt(t_570.clone(), Big::S(0i64))) | (((__nm_blt(t_571.clone(), t_569.clone())) | (__nm_blt(__nm_bsub(t_571.clone(), t_569.clone()), t_570.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_572 = (((__nm_btos(t_569.clone())) as u64)).wrapping_add(((__nm_btos(t_570.clone())) as u64));
if ((((((__nm_sbound(&*{t_568.clone()}, ((__nm_btos(t_569.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_568.clone()}, t_572)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_573 = __nm_sslice(&*{t_568}, ((__nm_btos(t_569)) as u64), ((__nm_btos(t_570)) as u64));
t_574 = __nm_cat(t_563, &*{t_573});
t_575 = Big::S(1i64);
t_576 = Big::S(36i64);
t_577 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_575.clone(), Big::S(0i64))) | (((__nm_blt(t_576.clone(), Big::S(0i64))) | (((__nm_blt(t_577.clone(), t_575.clone())) | (__nm_blt(__nm_bsub(t_577.clone(), t_575.clone()), t_576.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_578 = (((__nm_btos(t_575.clone())) as u64)).wrapping_add(((__nm_btos(t_576.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_575.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_578)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_579 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_575)) as u64), ((__nm_btos(t_576)) as u64));
t_580 = Big::S(14i64);
t_581 = Big::S(4i64);
t_582 = __nm_bofu(((__nm_sblen(&*{t_579.clone()})) as u128));
if (((__nm_blt(t_580.clone(), Big::S(0i64))) | (((__nm_blt(t_581.clone(), Big::S(0i64))) | (((__nm_blt(t_582.clone(), t_580.clone())) | (__nm_blt(__nm_bsub(t_582.clone(), t_580.clone()), t_581.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_583 = (((__nm_btos(t_580.clone())) as u64)).wrapping_add(((__nm_btos(t_581.clone())) as u64));
if ((((((__nm_sbound(&*{t_579.clone()}, ((__nm_btos(t_580.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_579.clone()}, t_583)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_584 = __nm_sslice(&*{t_579}, ((__nm_btos(t_580)) as u64), ((__nm_btos(t_581)) as u64));
t_585 = __nm_cat(t_574, &*{t_584});
t_586 = Big::S(1i64);
t_587 = Big::S(36i64);
t_588 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_586.clone(), Big::S(0i64))) | (((__nm_blt(t_587.clone(), Big::S(0i64))) | (((__nm_blt(t_588.clone(), t_586.clone())) | (__nm_blt(__nm_bsub(t_588.clone(), t_586.clone()), t_587.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_589 = (((__nm_btos(t_586.clone())) as u64)).wrapping_add(((__nm_btos(t_587.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_586.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_589)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_590 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_586)) as u64), ((__nm_btos(t_587)) as u64));
t_591 = Big::S(19i64);
t_592 = Big::S(4i64);
t_593 = __nm_bofu(((__nm_sblen(&*{t_590.clone()})) as u128));
if (((__nm_blt(t_591.clone(), Big::S(0i64))) | (((__nm_blt(t_592.clone(), Big::S(0i64))) | (((__nm_blt(t_593.clone(), t_591.clone())) | (__nm_blt(__nm_bsub(t_593.clone(), t_591.clone()), t_592.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_594 = (((__nm_btos(t_591.clone())) as u64)).wrapping_add(((__nm_btos(t_592.clone())) as u64));
if ((((((__nm_sbound(&*{t_590.clone()}, ((__nm_btos(t_591.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_590.clone()}, t_594)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_595 = __nm_sslice(&*{t_590}, ((__nm_btos(t_591)) as u64), ((__nm_btos(t_592)) as u64));
t_596 = __nm_cat(t_585, &*{t_595});
t_597 = Big::S(1i64);
t_598 = Big::S(36i64);
t_599 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_597.clone(), Big::S(0i64))) | (((__nm_blt(t_598.clone(), Big::S(0i64))) | (((__nm_blt(t_599.clone(), t_597.clone())) | (__nm_blt(__nm_bsub(t_599.clone(), t_597.clone()), t_598.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_600 = (((__nm_btos(t_597.clone())) as u64)).wrapping_add(((__nm_btos(t_598.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_597.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_600)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_601 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_597)) as u64), ((__nm_btos(t_598)) as u64));
t_602 = Big::S(24i64);
t_603 = Big::S(12i64);
t_604 = __nm_bofu(((__nm_sblen(&*{t_601.clone()})) as u128));
if (((__nm_blt(t_602.clone(), Big::S(0i64))) | (((__nm_blt(t_603.clone(), Big::S(0i64))) | (((__nm_blt(t_604.clone(), t_602.clone())) | (__nm_blt(__nm_bsub(t_604.clone(), t_602.clone()), t_603.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_605 = (((__nm_btos(t_602.clone())) as u64)).wrapping_add(((__nm_btos(t_603.clone())) as u64));
if ((((((__nm_sbound(&*{t_601.clone()}, ((__nm_btos(t_602.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_601.clone()}, t_605)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_606 = __nm_sslice(&*{t_601}, ((__nm_btos(t_602)) as u64), ((__nm_btos(t_603)) as u64));
t_607 = __nm_cat(t_596, &*{t_606});
t_608 = k_std_str_lower_ascii_e68674d5(t_607);
t_609 = Big::S(8i64);
t_610 = Big::S(4i64);
t_611 = __nm_bofu(((__nm_sblen(&*{t_608.clone()})) as u128));
if (((__nm_blt(t_609.clone(), Big::S(0i64))) | (((__nm_blt(t_610.clone(), Big::S(0i64))) | (((__nm_blt(t_611.clone(), t_609.clone())) | (__nm_blt(__nm_bsub(t_611.clone(), t_609.clone()), t_610.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_612 = (((__nm_btos(t_609.clone())) as u64)).wrapping_add(((__nm_btos(t_610.clone())) as u64));
if ((((((__nm_sbound(&*{t_608.clone()}, ((__nm_btos(t_609.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_608.clone()}, t_612)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_613 = __nm_sslice(&*{t_608}, ((__nm_btos(t_609)) as u64), ((__nm_btos(t_610)) as u64));
t_614 = __nm_cat(t_553, &*{t_613});
t_615 = __nm_cat(t_614, &*{"-"});
t_616 = Big::S(1i64);
t_617 = Big::S(36i64);
t_618 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_616.clone(), Big::S(0i64))) | (((__nm_blt(t_617.clone(), Big::S(0i64))) | (((__nm_blt(t_618.clone(), t_616.clone())) | (__nm_blt(__nm_bsub(t_618.clone(), t_616.clone()), t_617.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_619 = (((__nm_btos(t_616.clone())) as u64)).wrapping_add(((__nm_btos(t_617.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_616.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_619)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_620 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_616)) as u64), ((__nm_btos(t_617)) as u64));
t_621 = Big::S(0i64);
t_622 = Big::S(8i64);
t_623 = __nm_bofu(((__nm_sblen(&*{t_620.clone()})) as u128));
if (((__nm_blt(t_621.clone(), Big::S(0i64))) | (((__nm_blt(t_622.clone(), Big::S(0i64))) | (((__nm_blt(t_623.clone(), t_621.clone())) | (__nm_blt(__nm_bsub(t_623.clone(), t_621.clone()), t_622.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_624 = (((__nm_btos(t_621.clone())) as u64)).wrapping_add(((__nm_btos(t_622.clone())) as u64));
if ((((((__nm_sbound(&*{t_620.clone()}, ((__nm_btos(t_621.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_620.clone()}, t_624)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_625 = __nm_sslice(&*{t_620}, ((__nm_btos(t_621)) as u64), ((__nm_btos(t_622)) as u64));
t_626 = Big::S(1i64);
t_627 = Big::S(36i64);
t_628 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_626.clone(), Big::S(0i64))) | (((__nm_blt(t_627.clone(), Big::S(0i64))) | (((__nm_blt(t_628.clone(), t_626.clone())) | (__nm_blt(__nm_bsub(t_628.clone(), t_626.clone()), t_627.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_629 = (((__nm_btos(t_626.clone())) as u64)).wrapping_add(((__nm_btos(t_627.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_626.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_629)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_630 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_626)) as u64), ((__nm_btos(t_627)) as u64));
t_631 = Big::S(9i64);
t_632 = Big::S(4i64);
t_633 = __nm_bofu(((__nm_sblen(&*{t_630.clone()})) as u128));
if (((__nm_blt(t_631.clone(), Big::S(0i64))) | (((__nm_blt(t_632.clone(), Big::S(0i64))) | (((__nm_blt(t_633.clone(), t_631.clone())) | (__nm_blt(__nm_bsub(t_633.clone(), t_631.clone()), t_632.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_634 = (((__nm_btos(t_631.clone())) as u64)).wrapping_add(((__nm_btos(t_632.clone())) as u64));
if ((((((__nm_sbound(&*{t_630.clone()}, ((__nm_btos(t_631.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_630.clone()}, t_634)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_635 = __nm_sslice(&*{t_630}, ((__nm_btos(t_631)) as u64), ((__nm_btos(t_632)) as u64));
t_636 = __nm_cat(t_625, &*{t_635});
t_637 = Big::S(1i64);
t_638 = Big::S(36i64);
t_639 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_637.clone(), Big::S(0i64))) | (((__nm_blt(t_638.clone(), Big::S(0i64))) | (((__nm_blt(t_639.clone(), t_637.clone())) | (__nm_blt(__nm_bsub(t_639.clone(), t_637.clone()), t_638.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_640 = (((__nm_btos(t_637.clone())) as u64)).wrapping_add(((__nm_btos(t_638.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_637.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_640)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_641 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_637)) as u64), ((__nm_btos(t_638)) as u64));
t_642 = Big::S(14i64);
t_643 = Big::S(4i64);
t_644 = __nm_bofu(((__nm_sblen(&*{t_641.clone()})) as u128));
if (((__nm_blt(t_642.clone(), Big::S(0i64))) | (((__nm_blt(t_643.clone(), Big::S(0i64))) | (((__nm_blt(t_644.clone(), t_642.clone())) | (__nm_blt(__nm_bsub(t_644.clone(), t_642.clone()), t_643.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_645 = (((__nm_btos(t_642.clone())) as u64)).wrapping_add(((__nm_btos(t_643.clone())) as u64));
if ((((((__nm_sbound(&*{t_641.clone()}, ((__nm_btos(t_642.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_641.clone()}, t_645)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_646 = __nm_sslice(&*{t_641}, ((__nm_btos(t_642)) as u64), ((__nm_btos(t_643)) as u64));
t_647 = __nm_cat(t_636, &*{t_646});
t_648 = Big::S(1i64);
t_649 = Big::S(36i64);
t_650 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_648.clone(), Big::S(0i64))) | (((__nm_blt(t_649.clone(), Big::S(0i64))) | (((__nm_blt(t_650.clone(), t_648.clone())) | (__nm_blt(__nm_bsub(t_650.clone(), t_648.clone()), t_649.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_651 = (((__nm_btos(t_648.clone())) as u64)).wrapping_add(((__nm_btos(t_649.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_648.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_651)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_652 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_648)) as u64), ((__nm_btos(t_649)) as u64));
t_653 = Big::S(19i64);
t_654 = Big::S(4i64);
t_655 = __nm_bofu(((__nm_sblen(&*{t_652.clone()})) as u128));
if (((__nm_blt(t_653.clone(), Big::S(0i64))) | (((__nm_blt(t_654.clone(), Big::S(0i64))) | (((__nm_blt(t_655.clone(), t_653.clone())) | (__nm_blt(__nm_bsub(t_655.clone(), t_653.clone()), t_654.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_656 = (((__nm_btos(t_653.clone())) as u64)).wrapping_add(((__nm_btos(t_654.clone())) as u64));
if ((((((__nm_sbound(&*{t_652.clone()}, ((__nm_btos(t_653.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_652.clone()}, t_656)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_657 = __nm_sslice(&*{t_652}, ((__nm_btos(t_653)) as u64), ((__nm_btos(t_654)) as u64));
t_658 = __nm_cat(t_647, &*{t_657});
t_659 = Big::S(1i64);
t_660 = Big::S(36i64);
t_661 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_659.clone(), Big::S(0i64))) | (((__nm_blt(t_660.clone(), Big::S(0i64))) | (((__nm_blt(t_661.clone(), t_659.clone())) | (__nm_blt(__nm_bsub(t_661.clone(), t_659.clone()), t_660.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_662 = (((__nm_btos(t_659.clone())) as u64)).wrapping_add(((__nm_btos(t_660.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_659.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_662)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_663 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_659)) as u64), ((__nm_btos(t_660)) as u64));
t_664 = Big::S(24i64);
t_665 = Big::S(12i64);
t_666 = __nm_bofu(((__nm_sblen(&*{t_663.clone()})) as u128));
if (((__nm_blt(t_664.clone(), Big::S(0i64))) | (((__nm_blt(t_665.clone(), Big::S(0i64))) | (((__nm_blt(t_666.clone(), t_664.clone())) | (__nm_blt(__nm_bsub(t_666.clone(), t_664.clone()), t_665.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_667 = (((__nm_btos(t_664.clone())) as u64)).wrapping_add(((__nm_btos(t_665.clone())) as u64));
if ((((((__nm_sbound(&*{t_663.clone()}, ((__nm_btos(t_664.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_663.clone()}, t_667)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_668 = __nm_sslice(&*{t_663}, ((__nm_btos(t_664)) as u64), ((__nm_btos(t_665)) as u64));
t_669 = __nm_cat(t_658, &*{t_668});
t_670 = k_std_str_lower_ascii_e68674d5(t_669);
t_671 = Big::S(12i64);
t_672 = Big::S(4i64);
t_673 = __nm_bofu(((__nm_sblen(&*{t_670.clone()})) as u128));
if (((__nm_blt(t_671.clone(), Big::S(0i64))) | (((__nm_blt(t_672.clone(), Big::S(0i64))) | (((__nm_blt(t_673.clone(), t_671.clone())) | (__nm_blt(__nm_bsub(t_673.clone(), t_671.clone()), t_672.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_674 = (((__nm_btos(t_671.clone())) as u64)).wrapping_add(((__nm_btos(t_672.clone())) as u64));
if ((((((__nm_sbound(&*{t_670.clone()}, ((__nm_btos(t_671.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_670.clone()}, t_674)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_675 = __nm_sslice(&*{t_670}, ((__nm_btos(t_671)) as u64), ((__nm_btos(t_672)) as u64));
t_676 = __nm_cat(t_615, &*{t_675});
t_677 = __nm_cat(t_676, &*{"-"});
t_678 = Big::S(1i64);
t_679 = Big::S(36i64);
t_680 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_678.clone(), Big::S(0i64))) | (((__nm_blt(t_679.clone(), Big::S(0i64))) | (((__nm_blt(t_680.clone(), t_678.clone())) | (__nm_blt(__nm_bsub(t_680.clone(), t_678.clone()), t_679.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_681 = (((__nm_btos(t_678.clone())) as u64)).wrapping_add(((__nm_btos(t_679.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_678.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_681)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_682 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_678)) as u64), ((__nm_btos(t_679)) as u64));
t_683 = Big::S(0i64);
t_684 = Big::S(8i64);
t_685 = __nm_bofu(((__nm_sblen(&*{t_682.clone()})) as u128));
if (((__nm_blt(t_683.clone(), Big::S(0i64))) | (((__nm_blt(t_684.clone(), Big::S(0i64))) | (((__nm_blt(t_685.clone(), t_683.clone())) | (__nm_blt(__nm_bsub(t_685.clone(), t_683.clone()), t_684.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_686 = (((__nm_btos(t_683.clone())) as u64)).wrapping_add(((__nm_btos(t_684.clone())) as u64));
if ((((((__nm_sbound(&*{t_682.clone()}, ((__nm_btos(t_683.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_682.clone()}, t_686)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_687 = __nm_sslice(&*{t_682}, ((__nm_btos(t_683)) as u64), ((__nm_btos(t_684)) as u64));
t_688 = Big::S(1i64);
t_689 = Big::S(36i64);
t_690 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_688.clone(), Big::S(0i64))) | (((__nm_blt(t_689.clone(), Big::S(0i64))) | (((__nm_blt(t_690.clone(), t_688.clone())) | (__nm_blt(__nm_bsub(t_690.clone(), t_688.clone()), t_689.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_691 = (((__nm_btos(t_688.clone())) as u64)).wrapping_add(((__nm_btos(t_689.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_688.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_691)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_692 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_688)) as u64), ((__nm_btos(t_689)) as u64));
t_693 = Big::S(9i64);
t_694 = Big::S(4i64);
t_695 = __nm_bofu(((__nm_sblen(&*{t_692.clone()})) as u128));
if (((__nm_blt(t_693.clone(), Big::S(0i64))) | (((__nm_blt(t_694.clone(), Big::S(0i64))) | (((__nm_blt(t_695.clone(), t_693.clone())) | (__nm_blt(__nm_bsub(t_695.clone(), t_693.clone()), t_694.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_696 = (((__nm_btos(t_693.clone())) as u64)).wrapping_add(((__nm_btos(t_694.clone())) as u64));
if ((((((__nm_sbound(&*{t_692.clone()}, ((__nm_btos(t_693.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_692.clone()}, t_696)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_697 = __nm_sslice(&*{t_692}, ((__nm_btos(t_693)) as u64), ((__nm_btos(t_694)) as u64));
t_698 = __nm_cat(t_687, &*{t_697});
t_699 = Big::S(1i64);
t_700 = Big::S(36i64);
t_701 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_699.clone(), Big::S(0i64))) | (((__nm_blt(t_700.clone(), Big::S(0i64))) | (((__nm_blt(t_701.clone(), t_699.clone())) | (__nm_blt(__nm_bsub(t_701.clone(), t_699.clone()), t_700.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_702 = (((__nm_btos(t_699.clone())) as u64)).wrapping_add(((__nm_btos(t_700.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_699.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_702)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_703 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_699)) as u64), ((__nm_btos(t_700)) as u64));
t_704 = Big::S(14i64);
t_705 = Big::S(4i64);
t_706 = __nm_bofu(((__nm_sblen(&*{t_703.clone()})) as u128));
if (((__nm_blt(t_704.clone(), Big::S(0i64))) | (((__nm_blt(t_705.clone(), Big::S(0i64))) | (((__nm_blt(t_706.clone(), t_704.clone())) | (__nm_blt(__nm_bsub(t_706.clone(), t_704.clone()), t_705.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_707 = (((__nm_btos(t_704.clone())) as u64)).wrapping_add(((__nm_btos(t_705.clone())) as u64));
if ((((((__nm_sbound(&*{t_703.clone()}, ((__nm_btos(t_704.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_703.clone()}, t_707)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_708 = __nm_sslice(&*{t_703}, ((__nm_btos(t_704)) as u64), ((__nm_btos(t_705)) as u64));
t_709 = __nm_cat(t_698, &*{t_708});
t_710 = Big::S(1i64);
t_711 = Big::S(36i64);
t_712 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_710.clone(), Big::S(0i64))) | (((__nm_blt(t_711.clone(), Big::S(0i64))) | (((__nm_blt(t_712.clone(), t_710.clone())) | (__nm_blt(__nm_bsub(t_712.clone(), t_710.clone()), t_711.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_713 = (((__nm_btos(t_710.clone())) as u64)).wrapping_add(((__nm_btos(t_711.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_710.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_713)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_714 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_710)) as u64), ((__nm_btos(t_711)) as u64));
t_715 = Big::S(19i64);
t_716 = Big::S(4i64);
t_717 = __nm_bofu(((__nm_sblen(&*{t_714.clone()})) as u128));
if (((__nm_blt(t_715.clone(), Big::S(0i64))) | (((__nm_blt(t_716.clone(), Big::S(0i64))) | (((__nm_blt(t_717.clone(), t_715.clone())) | (__nm_blt(__nm_bsub(t_717.clone(), t_715.clone()), t_716.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_718 = (((__nm_btos(t_715.clone())) as u64)).wrapping_add(((__nm_btos(t_716.clone())) as u64));
if ((((((__nm_sbound(&*{t_714.clone()}, ((__nm_btos(t_715.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_714.clone()}, t_718)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_719 = __nm_sslice(&*{t_714}, ((__nm_btos(t_715)) as u64), ((__nm_btos(t_716)) as u64));
t_720 = __nm_cat(t_709, &*{t_719});
t_721 = Big::S(1i64);
t_722 = Big::S(36i64);
t_723 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_721.clone(), Big::S(0i64))) | (((__nm_blt(t_722.clone(), Big::S(0i64))) | (((__nm_blt(t_723.clone(), t_721.clone())) | (__nm_blt(__nm_bsub(t_723.clone(), t_721.clone()), t_722.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_724 = (((__nm_btos(t_721.clone())) as u64)).wrapping_add(((__nm_btos(t_722.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_721.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_724)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_725 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_721)) as u64), ((__nm_btos(t_722)) as u64));
t_726 = Big::S(24i64);
t_727 = Big::S(12i64);
t_728 = __nm_bofu(((__nm_sblen(&*{t_725.clone()})) as u128));
if (((__nm_blt(t_726.clone(), Big::S(0i64))) | (((__nm_blt(t_727.clone(), Big::S(0i64))) | (((__nm_blt(t_728.clone(), t_726.clone())) | (__nm_blt(__nm_bsub(t_728.clone(), t_726.clone()), t_727.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_729 = (((__nm_btos(t_726.clone())) as u64)).wrapping_add(((__nm_btos(t_727.clone())) as u64));
if ((((((__nm_sbound(&*{t_725.clone()}, ((__nm_btos(t_726.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_725.clone()}, t_729)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_730 = __nm_sslice(&*{t_725}, ((__nm_btos(t_726)) as u64), ((__nm_btos(t_727)) as u64));
t_731 = __nm_cat(t_720, &*{t_730});
t_732 = k_std_str_lower_ascii_e68674d5(t_731);
t_733 = Big::S(16i64);
t_734 = Big::S(4i64);
t_735 = __nm_bofu(((__nm_sblen(&*{t_732.clone()})) as u128));
if (((__nm_blt(t_733.clone(), Big::S(0i64))) | (((__nm_blt(t_734.clone(), Big::S(0i64))) | (((__nm_blt(t_735.clone(), t_733.clone())) | (__nm_blt(__nm_bsub(t_735.clone(), t_733.clone()), t_734.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_736 = (((__nm_btos(t_733.clone())) as u64)).wrapping_add(((__nm_btos(t_734.clone())) as u64));
if ((((((__nm_sbound(&*{t_732.clone()}, ((__nm_btos(t_733.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_732.clone()}, t_736)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_737 = __nm_sslice(&*{t_732}, ((__nm_btos(t_733)) as u64), ((__nm_btos(t_734)) as u64));
t_738 = __nm_cat(t_677, &*{t_737});
t_739 = __nm_cat(t_738, &*{"-"});
t_740 = Big::S(1i64);
t_741 = Big::S(36i64);
t_742 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_740.clone(), Big::S(0i64))) | (((__nm_blt(t_741.clone(), Big::S(0i64))) | (((__nm_blt(t_742.clone(), t_740.clone())) | (__nm_blt(__nm_bsub(t_742.clone(), t_740.clone()), t_741.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_743 = (((__nm_btos(t_740.clone())) as u64)).wrapping_add(((__nm_btos(t_741.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_740.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_743)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_744 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_740)) as u64), ((__nm_btos(t_741)) as u64));
t_745 = Big::S(0i64);
t_746 = Big::S(8i64);
t_747 = __nm_bofu(((__nm_sblen(&*{t_744.clone()})) as u128));
if (((__nm_blt(t_745.clone(), Big::S(0i64))) | (((__nm_blt(t_746.clone(), Big::S(0i64))) | (((__nm_blt(t_747.clone(), t_745.clone())) | (__nm_blt(__nm_bsub(t_747.clone(), t_745.clone()), t_746.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_748 = (((__nm_btos(t_745.clone())) as u64)).wrapping_add(((__nm_btos(t_746.clone())) as u64));
if ((((((__nm_sbound(&*{t_744.clone()}, ((__nm_btos(t_745.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_744.clone()}, t_748)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_749 = __nm_sslice(&*{t_744}, ((__nm_btos(t_745)) as u64), ((__nm_btos(t_746)) as u64));
t_750 = Big::S(1i64);
t_751 = Big::S(36i64);
t_752 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_750.clone(), Big::S(0i64))) | (((__nm_blt(t_751.clone(), Big::S(0i64))) | (((__nm_blt(t_752.clone(), t_750.clone())) | (__nm_blt(__nm_bsub(t_752.clone(), t_750.clone()), t_751.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_753 = (((__nm_btos(t_750.clone())) as u64)).wrapping_add(((__nm_btos(t_751.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_750.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_753)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_754 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_750)) as u64), ((__nm_btos(t_751)) as u64));
t_755 = Big::S(9i64);
t_756 = Big::S(4i64);
t_757 = __nm_bofu(((__nm_sblen(&*{t_754.clone()})) as u128));
if (((__nm_blt(t_755.clone(), Big::S(0i64))) | (((__nm_blt(t_756.clone(), Big::S(0i64))) | (((__nm_blt(t_757.clone(), t_755.clone())) | (__nm_blt(__nm_bsub(t_757.clone(), t_755.clone()), t_756.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_758 = (((__nm_btos(t_755.clone())) as u64)).wrapping_add(((__nm_btos(t_756.clone())) as u64));
if ((((((__nm_sbound(&*{t_754.clone()}, ((__nm_btos(t_755.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_754.clone()}, t_758)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_759 = __nm_sslice(&*{t_754}, ((__nm_btos(t_755)) as u64), ((__nm_btos(t_756)) as u64));
t_760 = __nm_cat(t_749, &*{t_759});
t_761 = Big::S(1i64);
t_762 = Big::S(36i64);
t_763 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_761.clone(), Big::S(0i64))) | (((__nm_blt(t_762.clone(), Big::S(0i64))) | (((__nm_blt(t_763.clone(), t_761.clone())) | (__nm_blt(__nm_bsub(t_763.clone(), t_761.clone()), t_762.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_764 = (((__nm_btos(t_761.clone())) as u64)).wrapping_add(((__nm_btos(t_762.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_761.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_764)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_765 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_761)) as u64), ((__nm_btos(t_762)) as u64));
t_766 = Big::S(14i64);
t_767 = Big::S(4i64);
t_768 = __nm_bofu(((__nm_sblen(&*{t_765.clone()})) as u128));
if (((__nm_blt(t_766.clone(), Big::S(0i64))) | (((__nm_blt(t_767.clone(), Big::S(0i64))) | (((__nm_blt(t_768.clone(), t_766.clone())) | (__nm_blt(__nm_bsub(t_768.clone(), t_766.clone()), t_767.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_769 = (((__nm_btos(t_766.clone())) as u64)).wrapping_add(((__nm_btos(t_767.clone())) as u64));
if ((((((__nm_sbound(&*{t_765.clone()}, ((__nm_btos(t_766.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_765.clone()}, t_769)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_770 = __nm_sslice(&*{t_765}, ((__nm_btos(t_766)) as u64), ((__nm_btos(t_767)) as u64));
t_771 = __nm_cat(t_760, &*{t_770});
t_772 = Big::S(1i64);
t_773 = Big::S(36i64);
t_774 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_772.clone(), Big::S(0i64))) | (((__nm_blt(t_773.clone(), Big::S(0i64))) | (((__nm_blt(t_774.clone(), t_772.clone())) | (__nm_blt(__nm_bsub(t_774.clone(), t_772.clone()), t_773.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_775 = (((__nm_btos(t_772.clone())) as u64)).wrapping_add(((__nm_btos(t_773.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_772.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_775)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_776 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_772)) as u64), ((__nm_btos(t_773)) as u64));
t_777 = Big::S(19i64);
t_778 = Big::S(4i64);
t_779 = __nm_bofu(((__nm_sblen(&*{t_776.clone()})) as u128));
if (((__nm_blt(t_777.clone(), Big::S(0i64))) | (((__nm_blt(t_778.clone(), Big::S(0i64))) | (((__nm_blt(t_779.clone(), t_777.clone())) | (__nm_blt(__nm_bsub(t_779.clone(), t_777.clone()), t_778.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_780 = (((__nm_btos(t_777.clone())) as u64)).wrapping_add(((__nm_btos(t_778.clone())) as u64));
if ((((((__nm_sbound(&*{t_776.clone()}, ((__nm_btos(t_777.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_776.clone()}, t_780)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_781 = __nm_sslice(&*{t_776}, ((__nm_btos(t_777)) as u64), ((__nm_btos(t_778)) as u64));
t_782 = __nm_cat(t_771, &*{t_781});
t_783 = Big::S(1i64);
t_784 = Big::S(36i64);
t_785 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_783.clone(), Big::S(0i64))) | (((__nm_blt(t_784.clone(), Big::S(0i64))) | (((__nm_blt(t_785.clone(), t_783.clone())) | (__nm_blt(__nm_bsub(t_785.clone(), t_783.clone()), t_784.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_786 = (((__nm_btos(t_783.clone())) as u64)).wrapping_add(((__nm_btos(t_784.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_783.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_786)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_787 = __nm_sslice(&*{t_6}, ((__nm_btos(t_783)) as u64), ((__nm_btos(t_784)) as u64));
t_788 = Big::S(24i64);
t_789 = Big::S(12i64);
t_790 = __nm_bofu(((__nm_sblen(&*{t_787.clone()})) as u128));
if (((__nm_blt(t_788.clone(), Big::S(0i64))) | (((__nm_blt(t_789.clone(), Big::S(0i64))) | (((__nm_blt(t_790.clone(), t_788.clone())) | (__nm_blt(__nm_bsub(t_790.clone(), t_788.clone()), t_789.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_791 = (((__nm_btos(t_788.clone())) as u64)).wrapping_add(((__nm_btos(t_789.clone())) as u64));
if ((((((__nm_sbound(&*{t_787.clone()}, ((__nm_btos(t_788.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_787.clone()}, t_791)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_792 = __nm_sslice(&*{t_787}, ((__nm_btos(t_788)) as u64), ((__nm_btos(t_789)) as u64));
t_793 = __nm_cat(t_782, &*{t_792});
t_794 = k_std_str_lower_ascii_e68674d5(t_793);
t_795 = Big::S(20i64);
t_796 = Big::S(12i64);
t_797 = __nm_bofu(((__nm_sblen(&*{t_794.clone()})) as u128));
if (((__nm_blt(t_795.clone(), Big::S(0i64))) | (((__nm_blt(t_796.clone(), Big::S(0i64))) | (((__nm_blt(t_797.clone(), t_795.clone())) | (__nm_blt(__nm_bsub(t_797.clone(), t_795.clone()), t_796.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_798 = (((__nm_btos(t_795.clone())) as u64)).wrapping_add(((__nm_btos(t_796.clone())) as u64));
if ((((((__nm_sbound(&*{t_794.clone()}, ((__nm_btos(t_795.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_794.clone()}, t_798)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_799 = __nm_sslice(&*{t_794}, ((__nm_btos(t_795)) as u64), ((__nm_btos(t_796)) as u64));
t_800 = __nm_cat(t_739, &*{t_799});
r_801 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_800)) };
return r_801;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o14(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_804: Big;
let mut t_805: Big;
let mut t_806: u8;
let mut r_1252: Tstd_Option_ac72a09a;
let mut r_1253: Tstd_Option_ac72a09a;
t_804 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
t_805 = Big::S(45i64);
t_806 = __nm_beq(t_804, t_805);
if (t_806) != 0 {
r_1252 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o15(t_6);
} else {
r_1252 = __nm_ce976b50b3a22bcf2();
}
r_1253 = r_1252;
return r_1253;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o15(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_807: Big;
let mut t_808: Big;
let mut t_809: Big;
let mut t_810: u64;
let mut t_811: Arc<String>;
let mut t_812: Arc<String>;
let mut t_813: u8;
let mut r_1251: Tstd_Option_ac72a09a;
let mut r_1252: Tstd_Option_ac72a09a;
t_807 = Big::S(0i64);
t_808 = Big::S(9i64);
t_809 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_807.clone(), Big::S(0i64))) | (((__nm_blt(t_808.clone(), Big::S(0i64))) | (((__nm_blt(t_809.clone(), t_807.clone())) | (__nm_blt(__nm_bsub(t_809.clone(), t_807.clone()), t_808.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_810 = (((__nm_btos(t_807.clone())) as u64)).wrapping_add(((__nm_btos(t_808.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_807.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_810)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_811 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_807)) as u64), ((__nm_btos(t_808)) as u64));
t_812 = k_std_str_lower_ascii_e68674d5(t_811);
t_813 = __nm_seq(&*{t_812}, &*{"urn:uuid:"});
if (t_813) != 0 {
r_1251 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o16(t_6);
} else {
r_1251 = __nm_ce976b50b3a22bcf2();
}
r_1252 = r_1251;
return r_1252;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o16(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_814: Big;
let mut t_815: Big;
let mut t_816: Big;
let mut t_817: u64;
let mut t_818: Arc<String>;
let mut t_819: Big;
let mut t_820: Big;
let mut t_821: u8;
let mut t_822: Big;
let mut t_823: Big;
let mut t_824: u8;
let mut t_825: Big;
let mut t_826: Big;
let mut t_827: Big;
let mut t_828: u64;
let mut t_829: Arc<String>;
let mut t_830: Big;
let mut t_831: Big;
let mut t_832: u8;
let mut t_833: Big;
let mut t_834: Big;
let mut t_835: u8;
let mut t_836: u8;
let mut t_837: Big;
let mut t_838: Big;
let mut t_839: Big;
let mut t_840: u64;
let mut t_841: Arc<String>;
let mut t_842: Big;
let mut t_843: Big;
let mut t_844: u8;
let mut t_845: Big;
let mut t_846: Big;
let mut t_847: u8;
let mut t_848: u8;
let mut t_849: Big;
let mut t_850: Big;
let mut t_851: Big;
let mut t_852: u64;
let mut t_853: Arc<String>;
let mut t_854: Big;
let mut t_855: Big;
let mut t_856: u8;
let mut t_857: Big;
let mut t_858: Big;
let mut t_859: u8;
let mut t_860: u8;
let mut r_1250: Tstd_Option_ac72a09a;
let mut r_1251: Tstd_Option_ac72a09a;
t_814 = Big::S(9i64);
t_815 = Big::S(36i64);
t_816 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_814.clone(), Big::S(0i64))) | (((__nm_blt(t_815.clone(), Big::S(0i64))) | (((__nm_blt(t_816.clone(), t_814.clone())) | (__nm_blt(__nm_bsub(t_816.clone(), t_814.clone()), t_815.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_817 = (((__nm_btos(t_814.clone())) as u64)).wrapping_add(((__nm_btos(t_815.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_814.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_817)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_818 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_814)) as u64), ((__nm_btos(t_815)) as u64));
t_819 = Big::S(8i64);
t_820 = __nm_bofu(((__nm_sblen(&*{t_818.clone()})) as u128));
if (((__nm_blt(t_819.clone(), Big::S(0i64))) | (__nm_ble(t_820, t_819.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_821 = __nm_sbat(&*{t_818}, ((__nm_btos(t_819)) as u64));
t_822 = __nm_bofu(((t_821) as u128));
t_823 = Big::S(45i64);
t_824 = __nm_beq(t_822, t_823);
t_825 = Big::S(9i64);
t_826 = Big::S(36i64);
t_827 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_825.clone(), Big::S(0i64))) | (((__nm_blt(t_826.clone(), Big::S(0i64))) | (((__nm_blt(t_827.clone(), t_825.clone())) | (__nm_blt(__nm_bsub(t_827.clone(), t_825.clone()), t_826.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_828 = (((__nm_btos(t_825.clone())) as u64)).wrapping_add(((__nm_btos(t_826.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_825.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_828)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_829 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_825)) as u64), ((__nm_btos(t_826)) as u64));
t_830 = Big::S(13i64);
t_831 = __nm_bofu(((__nm_sblen(&*{t_829.clone()})) as u128));
if (((__nm_blt(t_830.clone(), Big::S(0i64))) | (__nm_ble(t_831, t_830.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_832 = __nm_sbat(&*{t_829}, ((__nm_btos(t_830)) as u64));
t_833 = __nm_bofu(((t_832) as u128));
t_834 = Big::S(45i64);
t_835 = __nm_beq(t_833, t_834);
t_836 = ((t_824) & (t_835));
t_837 = Big::S(9i64);
t_838 = Big::S(36i64);
t_839 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_837.clone(), Big::S(0i64))) | (((__nm_blt(t_838.clone(), Big::S(0i64))) | (((__nm_blt(t_839.clone(), t_837.clone())) | (__nm_blt(__nm_bsub(t_839.clone(), t_837.clone()), t_838.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_840 = (((__nm_btos(t_837.clone())) as u64)).wrapping_add(((__nm_btos(t_838.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_837.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_840)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_841 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_837)) as u64), ((__nm_btos(t_838)) as u64));
t_842 = Big::S(18i64);
t_843 = __nm_bofu(((__nm_sblen(&*{t_841.clone()})) as u128));
if (((__nm_blt(t_842.clone(), Big::S(0i64))) | (__nm_ble(t_843, t_842.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_844 = __nm_sbat(&*{t_841}, ((__nm_btos(t_842)) as u64));
t_845 = __nm_bofu(((t_844) as u128));
t_846 = Big::S(45i64);
t_847 = __nm_beq(t_845, t_846);
t_848 = ((t_836) & (t_847));
t_849 = Big::S(9i64);
t_850 = Big::S(36i64);
t_851 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_849.clone(), Big::S(0i64))) | (((__nm_blt(t_850.clone(), Big::S(0i64))) | (((__nm_blt(t_851.clone(), t_849.clone())) | (__nm_blt(__nm_bsub(t_851.clone(), t_849.clone()), t_850.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_852 = (((__nm_btos(t_849.clone())) as u64)).wrapping_add(((__nm_btos(t_850.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_849.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_852)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_853 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_849)) as u64), ((__nm_btos(t_850)) as u64));
t_854 = Big::S(23i64);
t_855 = __nm_bofu(((__nm_sblen(&*{t_853.clone()})) as u128));
if (((__nm_blt(t_854.clone(), Big::S(0i64))) | (__nm_ble(t_855, t_854.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_856 = __nm_sbat(&*{t_853}, ((__nm_btos(t_854)) as u64));
t_857 = __nm_bofu(((t_856) as u128));
t_858 = Big::S(45i64);
t_859 = __nm_beq(t_857, t_858);
t_860 = ((t_848) & (t_859));
if (t_860) != 0 {
r_1250 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o17(t_6);
} else {
r_1250 = __nm_ce976b50b3a22bcf2();
}
r_1251 = r_1250;
return r_1251;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o17(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_884: Arc<dyn Fn(u8) -> u8>;
let mut t_885: Big;
let mut t_886: Big;
let mut t_887: Big;
let mut t_888: u64;
let mut t_889: Arc<String>;
let mut t_890: Big;
let mut t_891: Big;
let mut t_892: Big;
let mut t_893: u64;
let mut t_894: Arc<String>;
let mut t_895: Big;
let mut t_896: Big;
let mut t_897: Big;
let mut t_898: u64;
let mut t_899: Arc<String>;
let mut t_900: Big;
let mut t_901: Big;
let mut t_902: Big;
let mut t_903: u64;
let mut t_904: Arc<String>;
let mut t_905: Arc<String>;
let mut t_906: Big;
let mut t_907: Big;
let mut t_908: Big;
let mut t_909: u64;
let mut t_910: Arc<String>;
let mut t_911: Big;
let mut t_912: Big;
let mut t_913: Big;
let mut t_914: u64;
let mut t_915: Arc<String>;
let mut t_916: Arc<String>;
let mut t_917: Big;
let mut t_918: Big;
let mut t_919: Big;
let mut t_920: u64;
let mut t_921: Arc<String>;
let mut t_922: Big;
let mut t_923: Big;
let mut t_924: Big;
let mut t_925: u64;
let mut t_926: Arc<String>;
let mut t_927: Arc<String>;
let mut t_928: Big;
let mut t_929: Big;
let mut t_930: Big;
let mut t_931: u64;
let mut t_932: Arc<String>;
let mut t_933: Big;
let mut t_934: Big;
let mut t_935: Big;
let mut t_936: u64;
let mut t_937: Arc<String>;
let mut t_938: Arc<String>;
let mut t_939: Arc<Vec<u8>>;
let mut t_940: u8;
let mut r_1249: Tstd_Option_ac72a09a;
let mut r_1250: Tstd_Option_ac72a09a;
t_884 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_861(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_885 = Big::S(9i64);
t_886 = Big::S(36i64);
t_887 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_885.clone(), Big::S(0i64))) | (((__nm_blt(t_886.clone(), Big::S(0i64))) | (((__nm_blt(t_887.clone(), t_885.clone())) | (__nm_blt(__nm_bsub(t_887.clone(), t_885.clone()), t_886.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_888 = (((__nm_btos(t_885.clone())) as u64)).wrapping_add(((__nm_btos(t_886.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_885.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_888)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_889 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_885)) as u64), ((__nm_btos(t_886)) as u64));
t_890 = Big::S(0i64);
t_891 = Big::S(8i64);
t_892 = __nm_bofu(((__nm_sblen(&*{t_889.clone()})) as u128));
if (((__nm_blt(t_890.clone(), Big::S(0i64))) | (((__nm_blt(t_891.clone(), Big::S(0i64))) | (((__nm_blt(t_892.clone(), t_890.clone())) | (__nm_blt(__nm_bsub(t_892.clone(), t_890.clone()), t_891.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_893 = (((__nm_btos(t_890.clone())) as u64)).wrapping_add(((__nm_btos(t_891.clone())) as u64));
if ((((((__nm_sbound(&*{t_889.clone()}, ((__nm_btos(t_890.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_889.clone()}, t_893)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_894 = __nm_sslice(&*{t_889}, ((__nm_btos(t_890)) as u64), ((__nm_btos(t_891)) as u64));
t_895 = Big::S(9i64);
t_896 = Big::S(36i64);
t_897 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_895.clone(), Big::S(0i64))) | (((__nm_blt(t_896.clone(), Big::S(0i64))) | (((__nm_blt(t_897.clone(), t_895.clone())) | (__nm_blt(__nm_bsub(t_897.clone(), t_895.clone()), t_896.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_898 = (((__nm_btos(t_895.clone())) as u64)).wrapping_add(((__nm_btos(t_896.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_895.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_898)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_899 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_895)) as u64), ((__nm_btos(t_896)) as u64));
t_900 = Big::S(9i64);
t_901 = Big::S(4i64);
t_902 = __nm_bofu(((__nm_sblen(&*{t_899.clone()})) as u128));
if (((__nm_blt(t_900.clone(), Big::S(0i64))) | (((__nm_blt(t_901.clone(), Big::S(0i64))) | (((__nm_blt(t_902.clone(), t_900.clone())) | (__nm_blt(__nm_bsub(t_902.clone(), t_900.clone()), t_901.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_903 = (((__nm_btos(t_900.clone())) as u64)).wrapping_add(((__nm_btos(t_901.clone())) as u64));
if ((((((__nm_sbound(&*{t_899.clone()}, ((__nm_btos(t_900.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_899.clone()}, t_903)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_904 = __nm_sslice(&*{t_899}, ((__nm_btos(t_900)) as u64), ((__nm_btos(t_901)) as u64));
t_905 = __nm_cat(t_894, &*{t_904});
t_906 = Big::S(9i64);
t_907 = Big::S(36i64);
t_908 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_906.clone(), Big::S(0i64))) | (((__nm_blt(t_907.clone(), Big::S(0i64))) | (((__nm_blt(t_908.clone(), t_906.clone())) | (__nm_blt(__nm_bsub(t_908.clone(), t_906.clone()), t_907.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_909 = (((__nm_btos(t_906.clone())) as u64)).wrapping_add(((__nm_btos(t_907.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_906.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_909)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_910 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_906)) as u64), ((__nm_btos(t_907)) as u64));
t_911 = Big::S(14i64);
t_912 = Big::S(4i64);
t_913 = __nm_bofu(((__nm_sblen(&*{t_910.clone()})) as u128));
if (((__nm_blt(t_911.clone(), Big::S(0i64))) | (((__nm_blt(t_912.clone(), Big::S(0i64))) | (((__nm_blt(t_913.clone(), t_911.clone())) | (__nm_blt(__nm_bsub(t_913.clone(), t_911.clone()), t_912.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_914 = (((__nm_btos(t_911.clone())) as u64)).wrapping_add(((__nm_btos(t_912.clone())) as u64));
if ((((((__nm_sbound(&*{t_910.clone()}, ((__nm_btos(t_911.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_910.clone()}, t_914)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_915 = __nm_sslice(&*{t_910}, ((__nm_btos(t_911)) as u64), ((__nm_btos(t_912)) as u64));
t_916 = __nm_cat(t_905, &*{t_915});
t_917 = Big::S(9i64);
t_918 = Big::S(36i64);
t_919 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_917.clone(), Big::S(0i64))) | (((__nm_blt(t_918.clone(), Big::S(0i64))) | (((__nm_blt(t_919.clone(), t_917.clone())) | (__nm_blt(__nm_bsub(t_919.clone(), t_917.clone()), t_918.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_920 = (((__nm_btos(t_917.clone())) as u64)).wrapping_add(((__nm_btos(t_918.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_917.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_920)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_921 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_917)) as u64), ((__nm_btos(t_918)) as u64));
t_922 = Big::S(19i64);
t_923 = Big::S(4i64);
t_924 = __nm_bofu(((__nm_sblen(&*{t_921.clone()})) as u128));
if (((__nm_blt(t_922.clone(), Big::S(0i64))) | (((__nm_blt(t_923.clone(), Big::S(0i64))) | (((__nm_blt(t_924.clone(), t_922.clone())) | (__nm_blt(__nm_bsub(t_924.clone(), t_922.clone()), t_923.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_925 = (((__nm_btos(t_922.clone())) as u64)).wrapping_add(((__nm_btos(t_923.clone())) as u64));
if ((((((__nm_sbound(&*{t_921.clone()}, ((__nm_btos(t_922.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_921.clone()}, t_925)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_926 = __nm_sslice(&*{t_921}, ((__nm_btos(t_922)) as u64), ((__nm_btos(t_923)) as u64));
t_927 = __nm_cat(t_916, &*{t_926});
t_928 = Big::S(9i64);
t_929 = Big::S(36i64);
t_930 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_928.clone(), Big::S(0i64))) | (((__nm_blt(t_929.clone(), Big::S(0i64))) | (((__nm_blt(t_930.clone(), t_928.clone())) | (__nm_blt(__nm_bsub(t_930.clone(), t_928.clone()), t_929.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_931 = (((__nm_btos(t_928.clone())) as u64)).wrapping_add(((__nm_btos(t_929.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_928.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_931)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_932 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_928)) as u64), ((__nm_btos(t_929)) as u64));
t_933 = Big::S(24i64);
t_934 = Big::S(12i64);
t_935 = __nm_bofu(((__nm_sblen(&*{t_932.clone()})) as u128));
if (((__nm_blt(t_933.clone(), Big::S(0i64))) | (((__nm_blt(t_934.clone(), Big::S(0i64))) | (((__nm_blt(t_935.clone(), t_933.clone())) | (__nm_blt(__nm_bsub(t_935.clone(), t_933.clone()), t_934.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_936 = (((__nm_btos(t_933.clone())) as u64)).wrapping_add(((__nm_btos(t_934.clone())) as u64));
if ((((((__nm_sbound(&*{t_932.clone()}, ((__nm_btos(t_933.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_932.clone()}, t_936)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_937 = __nm_sslice(&*{t_932}, ((__nm_btos(t_933)) as u64), ((__nm_btos(t_934)) as u64));
t_938 = __nm_cat(t_927, &*{t_937});
t_939 = k_std_str_bytes_33c0a508(t_938);
t_940 = k_std_array_all_2c953a97_u(t_884, t_939);
if (t_940) != 0 {
r_1249 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o18(t_6);
} else {
r_1249 = __nm_ce976b50b3a22bcf2();
}
r_1250 = r_1249;
return r_1250;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o18(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_941: Big;
let mut t_942: Big;
let mut t_943: Big;
let mut t_944: u64;
let mut t_945: Arc<String>;
let mut t_946: Big;
let mut t_947: Big;
let mut t_948: Big;
let mut t_949: u64;
let mut t_950: Arc<String>;
let mut t_951: Big;
let mut t_952: Big;
let mut t_953: Big;
let mut t_954: u64;
let mut t_955: Arc<String>;
let mut t_956: Big;
let mut t_957: Big;
let mut t_958: Big;
let mut t_959: u64;
let mut t_960: Arc<String>;
let mut t_961: Arc<String>;
let mut t_962: Big;
let mut t_963: Big;
let mut t_964: Big;
let mut t_965: u64;
let mut t_966: Arc<String>;
let mut t_967: Big;
let mut t_968: Big;
let mut t_969: Big;
let mut t_970: u64;
let mut t_971: Arc<String>;
let mut t_972: Arc<String>;
let mut t_973: Big;
let mut t_974: Big;
let mut t_975: Big;
let mut t_976: u64;
let mut t_977: Arc<String>;
let mut t_978: Big;
let mut t_979: Big;
let mut t_980: Big;
let mut t_981: u64;
let mut t_982: Arc<String>;
let mut t_983: Arc<String>;
let mut t_984: Big;
let mut t_985: Big;
let mut t_986: Big;
let mut t_987: u64;
let mut t_988: Arc<String>;
let mut t_989: Big;
let mut t_990: Big;
let mut t_991: Big;
let mut t_992: u64;
let mut t_993: Arc<String>;
let mut t_994: Arc<String>;
let mut t_995: Arc<String>;
let mut t_996: Big;
let mut t_997: Big;
let mut t_998: Big;
let mut t_999: u64;
let mut t_1000: Arc<String>;
let mut t_1001: Arc<String>;
let mut t_1002: Big;
let mut t_1003: Big;
let mut t_1004: Big;
let mut t_1005: u64;
let mut t_1006: Arc<String>;
let mut t_1007: Big;
let mut t_1008: Big;
let mut t_1009: Big;
let mut t_1010: u64;
let mut t_1011: Arc<String>;
let mut t_1012: Big;
let mut t_1013: Big;
let mut t_1014: Big;
let mut t_1015: u64;
let mut t_1016: Arc<String>;
let mut t_1017: Big;
let mut t_1018: Big;
let mut t_1019: Big;
let mut t_1020: u64;
let mut t_1021: Arc<String>;
let mut t_1022: Arc<String>;
let mut t_1023: Big;
let mut t_1024: Big;
let mut t_1025: Big;
let mut t_1026: u64;
let mut t_1027: Arc<String>;
let mut t_1028: Big;
let mut t_1029: Big;
let mut t_1030: Big;
let mut t_1031: u64;
let mut t_1032: Arc<String>;
let mut t_1033: Arc<String>;
let mut t_1034: Big;
let mut t_1035: Big;
let mut t_1036: Big;
let mut t_1037: u64;
let mut t_1038: Arc<String>;
let mut t_1039: Big;
let mut t_1040: Big;
let mut t_1041: Big;
let mut t_1042: u64;
let mut t_1043: Arc<String>;
let mut t_1044: Arc<String>;
let mut t_1045: Big;
let mut t_1046: Big;
let mut t_1047: Big;
let mut t_1048: u64;
let mut t_1049: Arc<String>;
let mut t_1050: Big;
let mut t_1051: Big;
let mut t_1052: Big;
let mut t_1053: u64;
let mut t_1054: Arc<String>;
let mut t_1055: Arc<String>;
let mut t_1056: Arc<String>;
let mut t_1057: Big;
let mut t_1058: Big;
let mut t_1059: Big;
let mut t_1060: u64;
let mut t_1061: Arc<String>;
let mut t_1062: Arc<String>;
let mut t_1063: Arc<String>;
let mut t_1064: Big;
let mut t_1065: Big;
let mut t_1066: Big;
let mut t_1067: u64;
let mut t_1068: Arc<String>;
let mut t_1069: Big;
let mut t_1070: Big;
let mut t_1071: Big;
let mut t_1072: u64;
let mut t_1073: Arc<String>;
let mut t_1074: Big;
let mut t_1075: Big;
let mut t_1076: Big;
let mut t_1077: u64;
let mut t_1078: Arc<String>;
let mut t_1079: Big;
let mut t_1080: Big;
let mut t_1081: Big;
let mut t_1082: u64;
let mut t_1083: Arc<String>;
let mut t_1084: Arc<String>;
let mut t_1085: Big;
let mut t_1086: Big;
let mut t_1087: Big;
let mut t_1088: u64;
let mut t_1089: Arc<String>;
let mut t_1090: Big;
let mut t_1091: Big;
let mut t_1092: Big;
let mut t_1093: u64;
let mut t_1094: Arc<String>;
let mut t_1095: Arc<String>;
let mut t_1096: Big;
let mut t_1097: Big;
let mut t_1098: Big;
let mut t_1099: u64;
let mut t_1100: Arc<String>;
let mut t_1101: Big;
let mut t_1102: Big;
let mut t_1103: Big;
let mut t_1104: u64;
let mut t_1105: Arc<String>;
let mut t_1106: Arc<String>;
let mut t_1107: Big;
let mut t_1108: Big;
let mut t_1109: Big;
let mut t_1110: u64;
let mut t_1111: Arc<String>;
let mut t_1112: Big;
let mut t_1113: Big;
let mut t_1114: Big;
let mut t_1115: u64;
let mut t_1116: Arc<String>;
let mut t_1117: Arc<String>;
let mut t_1118: Arc<String>;
let mut t_1119: Big;
let mut t_1120: Big;
let mut t_1121: Big;
let mut t_1122: u64;
let mut t_1123: Arc<String>;
let mut t_1124: Arc<String>;
let mut t_1125: Arc<String>;
let mut t_1126: Big;
let mut t_1127: Big;
let mut t_1128: Big;
let mut t_1129: u64;
let mut t_1130: Arc<String>;
let mut t_1131: Big;
let mut t_1132: Big;
let mut t_1133: Big;
let mut t_1134: u64;
let mut t_1135: Arc<String>;
let mut t_1136: Big;
let mut t_1137: Big;
let mut t_1138: Big;
let mut t_1139: u64;
let mut t_1140: Arc<String>;
let mut t_1141: Big;
let mut t_1142: Big;
let mut t_1143: Big;
let mut t_1144: u64;
let mut t_1145: Arc<String>;
let mut t_1146: Arc<String>;
let mut t_1147: Big;
let mut t_1148: Big;
let mut t_1149: Big;
let mut t_1150: u64;
let mut t_1151: Arc<String>;
let mut t_1152: Big;
let mut t_1153: Big;
let mut t_1154: Big;
let mut t_1155: u64;
let mut t_1156: Arc<String>;
let mut t_1157: Arc<String>;
let mut t_1158: Big;
let mut t_1159: Big;
let mut t_1160: Big;
let mut t_1161: u64;
let mut t_1162: Arc<String>;
let mut t_1163: Big;
let mut t_1164: Big;
let mut t_1165: Big;
let mut t_1166: u64;
let mut t_1167: Arc<String>;
let mut t_1168: Arc<String>;
let mut t_1169: Big;
let mut t_1170: Big;
let mut t_1171: Big;
let mut t_1172: u64;
let mut t_1173: Arc<String>;
let mut t_1174: Big;
let mut t_1175: Big;
let mut t_1176: Big;
let mut t_1177: u64;
let mut t_1178: Arc<String>;
let mut t_1179: Arc<String>;
let mut t_1180: Arc<String>;
let mut t_1181: Big;
let mut t_1182: Big;
let mut t_1183: Big;
let mut t_1184: u64;
let mut t_1185: Arc<String>;
let mut t_1186: Arc<String>;
let mut t_1187: Arc<String>;
let mut t_1188: Big;
let mut t_1189: Big;
let mut t_1190: Big;
let mut t_1191: u64;
let mut t_1192: Arc<String>;
let mut t_1193: Big;
let mut t_1194: Big;
let mut t_1195: Big;
let mut t_1196: u64;
let mut t_1197: Arc<String>;
let mut t_1198: Big;
let mut t_1199: Big;
let mut t_1200: Big;
let mut t_1201: u64;
let mut t_1202: Arc<String>;
let mut t_1203: Big;
let mut t_1204: Big;
let mut t_1205: Big;
let mut t_1206: u64;
let mut t_1207: Arc<String>;
let mut t_1208: Arc<String>;
let mut t_1209: Big;
let mut t_1210: Big;
let mut t_1211: Big;
let mut t_1212: u64;
let mut t_1213: Arc<String>;
let mut t_1214: Big;
let mut t_1215: Big;
let mut t_1216: Big;
let mut t_1217: u64;
let mut t_1218: Arc<String>;
let mut t_1219: Arc<String>;
let mut t_1220: Big;
let mut t_1221: Big;
let mut t_1222: Big;
let mut t_1223: u64;
let mut t_1224: Arc<String>;
let mut t_1225: Big;
let mut t_1226: Big;
let mut t_1227: Big;
let mut t_1228: u64;
let mut t_1229: Arc<String>;
let mut t_1230: Arc<String>;
let mut t_1231: Big;
let mut t_1232: Big;
let mut t_1233: Big;
let mut t_1234: u64;
let mut t_1235: Arc<String>;
let mut t_1236: Big;
let mut t_1237: Big;
let mut t_1238: Big;
let mut t_1239: u64;
let mut t_1240: Arc<String>;
let mut t_1241: Arc<String>;
let mut t_1242: Arc<String>;
let mut t_1243: Big;
let mut t_1244: Big;
let mut t_1245: Big;
let mut t_1246: u64;
let mut t_1247: Arc<String>;
let mut t_1248: Arc<String>;
let mut r_1249: Tstd_Option_ac72a09a;
t_941 = Big::S(9i64);
t_942 = Big::S(36i64);
t_943 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_941.clone(), Big::S(0i64))) | (((__nm_blt(t_942.clone(), Big::S(0i64))) | (((__nm_blt(t_943.clone(), t_941.clone())) | (__nm_blt(__nm_bsub(t_943.clone(), t_941.clone()), t_942.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_944 = (((__nm_btos(t_941.clone())) as u64)).wrapping_add(((__nm_btos(t_942.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_941.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_944)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_945 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_941)) as u64), ((__nm_btos(t_942)) as u64));
t_946 = Big::S(0i64);
t_947 = Big::S(8i64);
t_948 = __nm_bofu(((__nm_sblen(&*{t_945.clone()})) as u128));
if (((__nm_blt(t_946.clone(), Big::S(0i64))) | (((__nm_blt(t_947.clone(), Big::S(0i64))) | (((__nm_blt(t_948.clone(), t_946.clone())) | (__nm_blt(__nm_bsub(t_948.clone(), t_946.clone()), t_947.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_949 = (((__nm_btos(t_946.clone())) as u64)).wrapping_add(((__nm_btos(t_947.clone())) as u64));
if ((((((__nm_sbound(&*{t_945.clone()}, ((__nm_btos(t_946.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_945.clone()}, t_949)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_950 = __nm_sslice(&*{t_945}, ((__nm_btos(t_946)) as u64), ((__nm_btos(t_947)) as u64));
t_951 = Big::S(9i64);
t_952 = Big::S(36i64);
t_953 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_951.clone(), Big::S(0i64))) | (((__nm_blt(t_952.clone(), Big::S(0i64))) | (((__nm_blt(t_953.clone(), t_951.clone())) | (__nm_blt(__nm_bsub(t_953.clone(), t_951.clone()), t_952.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_954 = (((__nm_btos(t_951.clone())) as u64)).wrapping_add(((__nm_btos(t_952.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_951.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_954)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_955 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_951)) as u64), ((__nm_btos(t_952)) as u64));
t_956 = Big::S(9i64);
t_957 = Big::S(4i64);
t_958 = __nm_bofu(((__nm_sblen(&*{t_955.clone()})) as u128));
if (((__nm_blt(t_956.clone(), Big::S(0i64))) | (((__nm_blt(t_957.clone(), Big::S(0i64))) | (((__nm_blt(t_958.clone(), t_956.clone())) | (__nm_blt(__nm_bsub(t_958.clone(), t_956.clone()), t_957.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_959 = (((__nm_btos(t_956.clone())) as u64)).wrapping_add(((__nm_btos(t_957.clone())) as u64));
if ((((((__nm_sbound(&*{t_955.clone()}, ((__nm_btos(t_956.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_955.clone()}, t_959)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_960 = __nm_sslice(&*{t_955}, ((__nm_btos(t_956)) as u64), ((__nm_btos(t_957)) as u64));
t_961 = __nm_cat(t_950, &*{t_960});
t_962 = Big::S(9i64);
t_963 = Big::S(36i64);
t_964 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_962.clone(), Big::S(0i64))) | (((__nm_blt(t_963.clone(), Big::S(0i64))) | (((__nm_blt(t_964.clone(), t_962.clone())) | (__nm_blt(__nm_bsub(t_964.clone(), t_962.clone()), t_963.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_965 = (((__nm_btos(t_962.clone())) as u64)).wrapping_add(((__nm_btos(t_963.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_962.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_965)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_966 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_962)) as u64), ((__nm_btos(t_963)) as u64));
t_967 = Big::S(14i64);
t_968 = Big::S(4i64);
t_969 = __nm_bofu(((__nm_sblen(&*{t_966.clone()})) as u128));
if (((__nm_blt(t_967.clone(), Big::S(0i64))) | (((__nm_blt(t_968.clone(), Big::S(0i64))) | (((__nm_blt(t_969.clone(), t_967.clone())) | (__nm_blt(__nm_bsub(t_969.clone(), t_967.clone()), t_968.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_970 = (((__nm_btos(t_967.clone())) as u64)).wrapping_add(((__nm_btos(t_968.clone())) as u64));
if ((((((__nm_sbound(&*{t_966.clone()}, ((__nm_btos(t_967.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_966.clone()}, t_970)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_971 = __nm_sslice(&*{t_966}, ((__nm_btos(t_967)) as u64), ((__nm_btos(t_968)) as u64));
t_972 = __nm_cat(t_961, &*{t_971});
t_973 = Big::S(9i64);
t_974 = Big::S(36i64);
t_975 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_973.clone(), Big::S(0i64))) | (((__nm_blt(t_974.clone(), Big::S(0i64))) | (((__nm_blt(t_975.clone(), t_973.clone())) | (__nm_blt(__nm_bsub(t_975.clone(), t_973.clone()), t_974.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_976 = (((__nm_btos(t_973.clone())) as u64)).wrapping_add(((__nm_btos(t_974.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_973.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_976)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_977 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_973)) as u64), ((__nm_btos(t_974)) as u64));
t_978 = Big::S(19i64);
t_979 = Big::S(4i64);
t_980 = __nm_bofu(((__nm_sblen(&*{t_977.clone()})) as u128));
if (((__nm_blt(t_978.clone(), Big::S(0i64))) | (((__nm_blt(t_979.clone(), Big::S(0i64))) | (((__nm_blt(t_980.clone(), t_978.clone())) | (__nm_blt(__nm_bsub(t_980.clone(), t_978.clone()), t_979.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_981 = (((__nm_btos(t_978.clone())) as u64)).wrapping_add(((__nm_btos(t_979.clone())) as u64));
if ((((((__nm_sbound(&*{t_977.clone()}, ((__nm_btos(t_978.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_977.clone()}, t_981)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_982 = __nm_sslice(&*{t_977}, ((__nm_btos(t_978)) as u64), ((__nm_btos(t_979)) as u64));
t_983 = __nm_cat(t_972, &*{t_982});
t_984 = Big::S(9i64);
t_985 = Big::S(36i64);
t_986 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_984.clone(), Big::S(0i64))) | (((__nm_blt(t_985.clone(), Big::S(0i64))) | (((__nm_blt(t_986.clone(), t_984.clone())) | (__nm_blt(__nm_bsub(t_986.clone(), t_984.clone()), t_985.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_987 = (((__nm_btos(t_984.clone())) as u64)).wrapping_add(((__nm_btos(t_985.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_984.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_987)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_988 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_984)) as u64), ((__nm_btos(t_985)) as u64));
t_989 = Big::S(24i64);
t_990 = Big::S(12i64);
t_991 = __nm_bofu(((__nm_sblen(&*{t_988.clone()})) as u128));
if (((__nm_blt(t_989.clone(), Big::S(0i64))) | (((__nm_blt(t_990.clone(), Big::S(0i64))) | (((__nm_blt(t_991.clone(), t_989.clone())) | (__nm_blt(__nm_bsub(t_991.clone(), t_989.clone()), t_990.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_992 = (((__nm_btos(t_989.clone())) as u64)).wrapping_add(((__nm_btos(t_990.clone())) as u64));
if ((((((__nm_sbound(&*{t_988.clone()}, ((__nm_btos(t_989.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_988.clone()}, t_992)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_993 = __nm_sslice(&*{t_988}, ((__nm_btos(t_989)) as u64), ((__nm_btos(t_990)) as u64));
t_994 = __nm_cat(t_983, &*{t_993});
t_995 = k_std_str_lower_ascii_e68674d5(t_994);
t_996 = Big::S(0i64);
t_997 = Big::S(8i64);
t_998 = __nm_bofu(((__nm_sblen(&*{t_995.clone()})) as u128));
if (((__nm_blt(t_996.clone(), Big::S(0i64))) | (((__nm_blt(t_997.clone(), Big::S(0i64))) | (((__nm_blt(t_998.clone(), t_996.clone())) | (__nm_blt(__nm_bsub(t_998.clone(), t_996.clone()), t_997.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_999 = (((__nm_btos(t_996.clone())) as u64)).wrapping_add(((__nm_btos(t_997.clone())) as u64));
if ((((((__nm_sbound(&*{t_995.clone()}, ((__nm_btos(t_996.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_995.clone()}, t_999)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1000 = __nm_sslice(&*{t_995}, ((__nm_btos(t_996)) as u64), ((__nm_btos(t_997)) as u64));
t_1001 = __nm_cat(t_1000, &*{"-"});
t_1002 = Big::S(9i64);
t_1003 = Big::S(36i64);
t_1004 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1002.clone(), Big::S(0i64))) | (((__nm_blt(t_1003.clone(), Big::S(0i64))) | (((__nm_blt(t_1004.clone(), t_1002.clone())) | (__nm_blt(__nm_bsub(t_1004.clone(), t_1002.clone()), t_1003.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1005 = (((__nm_btos(t_1002.clone())) as u64)).wrapping_add(((__nm_btos(t_1003.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1002.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1005)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1006 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1002)) as u64), ((__nm_btos(t_1003)) as u64));
t_1007 = Big::S(0i64);
t_1008 = Big::S(8i64);
t_1009 = __nm_bofu(((__nm_sblen(&*{t_1006.clone()})) as u128));
if (((__nm_blt(t_1007.clone(), Big::S(0i64))) | (((__nm_blt(t_1008.clone(), Big::S(0i64))) | (((__nm_blt(t_1009.clone(), t_1007.clone())) | (__nm_blt(__nm_bsub(t_1009.clone(), t_1007.clone()), t_1008.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1010 = (((__nm_btos(t_1007.clone())) as u64)).wrapping_add(((__nm_btos(t_1008.clone())) as u64));
if ((((((__nm_sbound(&*{t_1006.clone()}, ((__nm_btos(t_1007.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1006.clone()}, t_1010)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1011 = __nm_sslice(&*{t_1006}, ((__nm_btos(t_1007)) as u64), ((__nm_btos(t_1008)) as u64));
t_1012 = Big::S(9i64);
t_1013 = Big::S(36i64);
t_1014 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1012.clone(), Big::S(0i64))) | (((__nm_blt(t_1013.clone(), Big::S(0i64))) | (((__nm_blt(t_1014.clone(), t_1012.clone())) | (__nm_blt(__nm_bsub(t_1014.clone(), t_1012.clone()), t_1013.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1015 = (((__nm_btos(t_1012.clone())) as u64)).wrapping_add(((__nm_btos(t_1013.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1012.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1015)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1016 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1012)) as u64), ((__nm_btos(t_1013)) as u64));
t_1017 = Big::S(9i64);
t_1018 = Big::S(4i64);
t_1019 = __nm_bofu(((__nm_sblen(&*{t_1016.clone()})) as u128));
if (((__nm_blt(t_1017.clone(), Big::S(0i64))) | (((__nm_blt(t_1018.clone(), Big::S(0i64))) | (((__nm_blt(t_1019.clone(), t_1017.clone())) | (__nm_blt(__nm_bsub(t_1019.clone(), t_1017.clone()), t_1018.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1020 = (((__nm_btos(t_1017.clone())) as u64)).wrapping_add(((__nm_btos(t_1018.clone())) as u64));
if ((((((__nm_sbound(&*{t_1016.clone()}, ((__nm_btos(t_1017.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1016.clone()}, t_1020)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1021 = __nm_sslice(&*{t_1016}, ((__nm_btos(t_1017)) as u64), ((__nm_btos(t_1018)) as u64));
t_1022 = __nm_cat(t_1011, &*{t_1021});
t_1023 = Big::S(9i64);
t_1024 = Big::S(36i64);
t_1025 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1023.clone(), Big::S(0i64))) | (((__nm_blt(t_1024.clone(), Big::S(0i64))) | (((__nm_blt(t_1025.clone(), t_1023.clone())) | (__nm_blt(__nm_bsub(t_1025.clone(), t_1023.clone()), t_1024.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1026 = (((__nm_btos(t_1023.clone())) as u64)).wrapping_add(((__nm_btos(t_1024.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1023.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1026)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1027 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1023)) as u64), ((__nm_btos(t_1024)) as u64));
t_1028 = Big::S(14i64);
t_1029 = Big::S(4i64);
t_1030 = __nm_bofu(((__nm_sblen(&*{t_1027.clone()})) as u128));
if (((__nm_blt(t_1028.clone(), Big::S(0i64))) | (((__nm_blt(t_1029.clone(), Big::S(0i64))) | (((__nm_blt(t_1030.clone(), t_1028.clone())) | (__nm_blt(__nm_bsub(t_1030.clone(), t_1028.clone()), t_1029.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1031 = (((__nm_btos(t_1028.clone())) as u64)).wrapping_add(((__nm_btos(t_1029.clone())) as u64));
if ((((((__nm_sbound(&*{t_1027.clone()}, ((__nm_btos(t_1028.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1027.clone()}, t_1031)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1032 = __nm_sslice(&*{t_1027}, ((__nm_btos(t_1028)) as u64), ((__nm_btos(t_1029)) as u64));
t_1033 = __nm_cat(t_1022, &*{t_1032});
t_1034 = Big::S(9i64);
t_1035 = Big::S(36i64);
t_1036 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1034.clone(), Big::S(0i64))) | (((__nm_blt(t_1035.clone(), Big::S(0i64))) | (((__nm_blt(t_1036.clone(), t_1034.clone())) | (__nm_blt(__nm_bsub(t_1036.clone(), t_1034.clone()), t_1035.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1037 = (((__nm_btos(t_1034.clone())) as u64)).wrapping_add(((__nm_btos(t_1035.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1034.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1037)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1038 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1034)) as u64), ((__nm_btos(t_1035)) as u64));
t_1039 = Big::S(19i64);
t_1040 = Big::S(4i64);
t_1041 = __nm_bofu(((__nm_sblen(&*{t_1038.clone()})) as u128));
if (((__nm_blt(t_1039.clone(), Big::S(0i64))) | (((__nm_blt(t_1040.clone(), Big::S(0i64))) | (((__nm_blt(t_1041.clone(), t_1039.clone())) | (__nm_blt(__nm_bsub(t_1041.clone(), t_1039.clone()), t_1040.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1042 = (((__nm_btos(t_1039.clone())) as u64)).wrapping_add(((__nm_btos(t_1040.clone())) as u64));
if ((((((__nm_sbound(&*{t_1038.clone()}, ((__nm_btos(t_1039.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1038.clone()}, t_1042)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1043 = __nm_sslice(&*{t_1038}, ((__nm_btos(t_1039)) as u64), ((__nm_btos(t_1040)) as u64));
t_1044 = __nm_cat(t_1033, &*{t_1043});
t_1045 = Big::S(9i64);
t_1046 = Big::S(36i64);
t_1047 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1045.clone(), Big::S(0i64))) | (((__nm_blt(t_1046.clone(), Big::S(0i64))) | (((__nm_blt(t_1047.clone(), t_1045.clone())) | (__nm_blt(__nm_bsub(t_1047.clone(), t_1045.clone()), t_1046.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1048 = (((__nm_btos(t_1045.clone())) as u64)).wrapping_add(((__nm_btos(t_1046.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1045.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1048)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1049 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1045)) as u64), ((__nm_btos(t_1046)) as u64));
t_1050 = Big::S(24i64);
t_1051 = Big::S(12i64);
t_1052 = __nm_bofu(((__nm_sblen(&*{t_1049.clone()})) as u128));
if (((__nm_blt(t_1050.clone(), Big::S(0i64))) | (((__nm_blt(t_1051.clone(), Big::S(0i64))) | (((__nm_blt(t_1052.clone(), t_1050.clone())) | (__nm_blt(__nm_bsub(t_1052.clone(), t_1050.clone()), t_1051.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1053 = (((__nm_btos(t_1050.clone())) as u64)).wrapping_add(((__nm_btos(t_1051.clone())) as u64));
if ((((((__nm_sbound(&*{t_1049.clone()}, ((__nm_btos(t_1050.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1049.clone()}, t_1053)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1054 = __nm_sslice(&*{t_1049}, ((__nm_btos(t_1050)) as u64), ((__nm_btos(t_1051)) as u64));
t_1055 = __nm_cat(t_1044, &*{t_1054});
t_1056 = k_std_str_lower_ascii_e68674d5(t_1055);
t_1057 = Big::S(8i64);
t_1058 = Big::S(4i64);
t_1059 = __nm_bofu(((__nm_sblen(&*{t_1056.clone()})) as u128));
if (((__nm_blt(t_1057.clone(), Big::S(0i64))) | (((__nm_blt(t_1058.clone(), Big::S(0i64))) | (((__nm_blt(t_1059.clone(), t_1057.clone())) | (__nm_blt(__nm_bsub(t_1059.clone(), t_1057.clone()), t_1058.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1060 = (((__nm_btos(t_1057.clone())) as u64)).wrapping_add(((__nm_btos(t_1058.clone())) as u64));
if ((((((__nm_sbound(&*{t_1056.clone()}, ((__nm_btos(t_1057.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1056.clone()}, t_1060)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1061 = __nm_sslice(&*{t_1056}, ((__nm_btos(t_1057)) as u64), ((__nm_btos(t_1058)) as u64));
t_1062 = __nm_cat(t_1001, &*{t_1061});
t_1063 = __nm_cat(t_1062, &*{"-"});
t_1064 = Big::S(9i64);
t_1065 = Big::S(36i64);
t_1066 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1064.clone(), Big::S(0i64))) | (((__nm_blt(t_1065.clone(), Big::S(0i64))) | (((__nm_blt(t_1066.clone(), t_1064.clone())) | (__nm_blt(__nm_bsub(t_1066.clone(), t_1064.clone()), t_1065.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1067 = (((__nm_btos(t_1064.clone())) as u64)).wrapping_add(((__nm_btos(t_1065.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1064.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1067)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1068 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1064)) as u64), ((__nm_btos(t_1065)) as u64));
t_1069 = Big::S(0i64);
t_1070 = Big::S(8i64);
t_1071 = __nm_bofu(((__nm_sblen(&*{t_1068.clone()})) as u128));
if (((__nm_blt(t_1069.clone(), Big::S(0i64))) | (((__nm_blt(t_1070.clone(), Big::S(0i64))) | (((__nm_blt(t_1071.clone(), t_1069.clone())) | (__nm_blt(__nm_bsub(t_1071.clone(), t_1069.clone()), t_1070.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1072 = (((__nm_btos(t_1069.clone())) as u64)).wrapping_add(((__nm_btos(t_1070.clone())) as u64));
if ((((((__nm_sbound(&*{t_1068.clone()}, ((__nm_btos(t_1069.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1068.clone()}, t_1072)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1073 = __nm_sslice(&*{t_1068}, ((__nm_btos(t_1069)) as u64), ((__nm_btos(t_1070)) as u64));
t_1074 = Big::S(9i64);
t_1075 = Big::S(36i64);
t_1076 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1074.clone(), Big::S(0i64))) | (((__nm_blt(t_1075.clone(), Big::S(0i64))) | (((__nm_blt(t_1076.clone(), t_1074.clone())) | (__nm_blt(__nm_bsub(t_1076.clone(), t_1074.clone()), t_1075.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1077 = (((__nm_btos(t_1074.clone())) as u64)).wrapping_add(((__nm_btos(t_1075.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1074.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1077)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1078 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1074)) as u64), ((__nm_btos(t_1075)) as u64));
t_1079 = Big::S(9i64);
t_1080 = Big::S(4i64);
t_1081 = __nm_bofu(((__nm_sblen(&*{t_1078.clone()})) as u128));
if (((__nm_blt(t_1079.clone(), Big::S(0i64))) | (((__nm_blt(t_1080.clone(), Big::S(0i64))) | (((__nm_blt(t_1081.clone(), t_1079.clone())) | (__nm_blt(__nm_bsub(t_1081.clone(), t_1079.clone()), t_1080.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1082 = (((__nm_btos(t_1079.clone())) as u64)).wrapping_add(((__nm_btos(t_1080.clone())) as u64));
if ((((((__nm_sbound(&*{t_1078.clone()}, ((__nm_btos(t_1079.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1078.clone()}, t_1082)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1083 = __nm_sslice(&*{t_1078}, ((__nm_btos(t_1079)) as u64), ((__nm_btos(t_1080)) as u64));
t_1084 = __nm_cat(t_1073, &*{t_1083});
t_1085 = Big::S(9i64);
t_1086 = Big::S(36i64);
t_1087 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1085.clone(), Big::S(0i64))) | (((__nm_blt(t_1086.clone(), Big::S(0i64))) | (((__nm_blt(t_1087.clone(), t_1085.clone())) | (__nm_blt(__nm_bsub(t_1087.clone(), t_1085.clone()), t_1086.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1088 = (((__nm_btos(t_1085.clone())) as u64)).wrapping_add(((__nm_btos(t_1086.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1085.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1088)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1089 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1085)) as u64), ((__nm_btos(t_1086)) as u64));
t_1090 = Big::S(14i64);
t_1091 = Big::S(4i64);
t_1092 = __nm_bofu(((__nm_sblen(&*{t_1089.clone()})) as u128));
if (((__nm_blt(t_1090.clone(), Big::S(0i64))) | (((__nm_blt(t_1091.clone(), Big::S(0i64))) | (((__nm_blt(t_1092.clone(), t_1090.clone())) | (__nm_blt(__nm_bsub(t_1092.clone(), t_1090.clone()), t_1091.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1093 = (((__nm_btos(t_1090.clone())) as u64)).wrapping_add(((__nm_btos(t_1091.clone())) as u64));
if ((((((__nm_sbound(&*{t_1089.clone()}, ((__nm_btos(t_1090.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1089.clone()}, t_1093)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1094 = __nm_sslice(&*{t_1089}, ((__nm_btos(t_1090)) as u64), ((__nm_btos(t_1091)) as u64));
t_1095 = __nm_cat(t_1084, &*{t_1094});
t_1096 = Big::S(9i64);
t_1097 = Big::S(36i64);
t_1098 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1096.clone(), Big::S(0i64))) | (((__nm_blt(t_1097.clone(), Big::S(0i64))) | (((__nm_blt(t_1098.clone(), t_1096.clone())) | (__nm_blt(__nm_bsub(t_1098.clone(), t_1096.clone()), t_1097.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1099 = (((__nm_btos(t_1096.clone())) as u64)).wrapping_add(((__nm_btos(t_1097.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1096.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1099)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1100 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1096)) as u64), ((__nm_btos(t_1097)) as u64));
t_1101 = Big::S(19i64);
t_1102 = Big::S(4i64);
t_1103 = __nm_bofu(((__nm_sblen(&*{t_1100.clone()})) as u128));
if (((__nm_blt(t_1101.clone(), Big::S(0i64))) | (((__nm_blt(t_1102.clone(), Big::S(0i64))) | (((__nm_blt(t_1103.clone(), t_1101.clone())) | (__nm_blt(__nm_bsub(t_1103.clone(), t_1101.clone()), t_1102.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1104 = (((__nm_btos(t_1101.clone())) as u64)).wrapping_add(((__nm_btos(t_1102.clone())) as u64));
if ((((((__nm_sbound(&*{t_1100.clone()}, ((__nm_btos(t_1101.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1100.clone()}, t_1104)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1105 = __nm_sslice(&*{t_1100}, ((__nm_btos(t_1101)) as u64), ((__nm_btos(t_1102)) as u64));
t_1106 = __nm_cat(t_1095, &*{t_1105});
t_1107 = Big::S(9i64);
t_1108 = Big::S(36i64);
t_1109 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1107.clone(), Big::S(0i64))) | (((__nm_blt(t_1108.clone(), Big::S(0i64))) | (((__nm_blt(t_1109.clone(), t_1107.clone())) | (__nm_blt(__nm_bsub(t_1109.clone(), t_1107.clone()), t_1108.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1110 = (((__nm_btos(t_1107.clone())) as u64)).wrapping_add(((__nm_btos(t_1108.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1107.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1110)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1111 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1107)) as u64), ((__nm_btos(t_1108)) as u64));
t_1112 = Big::S(24i64);
t_1113 = Big::S(12i64);
t_1114 = __nm_bofu(((__nm_sblen(&*{t_1111.clone()})) as u128));
if (((__nm_blt(t_1112.clone(), Big::S(0i64))) | (((__nm_blt(t_1113.clone(), Big::S(0i64))) | (((__nm_blt(t_1114.clone(), t_1112.clone())) | (__nm_blt(__nm_bsub(t_1114.clone(), t_1112.clone()), t_1113.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1115 = (((__nm_btos(t_1112.clone())) as u64)).wrapping_add(((__nm_btos(t_1113.clone())) as u64));
if ((((((__nm_sbound(&*{t_1111.clone()}, ((__nm_btos(t_1112.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1111.clone()}, t_1115)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1116 = __nm_sslice(&*{t_1111}, ((__nm_btos(t_1112)) as u64), ((__nm_btos(t_1113)) as u64));
t_1117 = __nm_cat(t_1106, &*{t_1116});
t_1118 = k_std_str_lower_ascii_e68674d5(t_1117);
t_1119 = Big::S(12i64);
t_1120 = Big::S(4i64);
t_1121 = __nm_bofu(((__nm_sblen(&*{t_1118.clone()})) as u128));
if (((__nm_blt(t_1119.clone(), Big::S(0i64))) | (((__nm_blt(t_1120.clone(), Big::S(0i64))) | (((__nm_blt(t_1121.clone(), t_1119.clone())) | (__nm_blt(__nm_bsub(t_1121.clone(), t_1119.clone()), t_1120.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1122 = (((__nm_btos(t_1119.clone())) as u64)).wrapping_add(((__nm_btos(t_1120.clone())) as u64));
if ((((((__nm_sbound(&*{t_1118.clone()}, ((__nm_btos(t_1119.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1118.clone()}, t_1122)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1123 = __nm_sslice(&*{t_1118}, ((__nm_btos(t_1119)) as u64), ((__nm_btos(t_1120)) as u64));
t_1124 = __nm_cat(t_1063, &*{t_1123});
t_1125 = __nm_cat(t_1124, &*{"-"});
t_1126 = Big::S(9i64);
t_1127 = Big::S(36i64);
t_1128 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1126.clone(), Big::S(0i64))) | (((__nm_blt(t_1127.clone(), Big::S(0i64))) | (((__nm_blt(t_1128.clone(), t_1126.clone())) | (__nm_blt(__nm_bsub(t_1128.clone(), t_1126.clone()), t_1127.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1129 = (((__nm_btos(t_1126.clone())) as u64)).wrapping_add(((__nm_btos(t_1127.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1126.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1129)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1130 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1126)) as u64), ((__nm_btos(t_1127)) as u64));
t_1131 = Big::S(0i64);
t_1132 = Big::S(8i64);
t_1133 = __nm_bofu(((__nm_sblen(&*{t_1130.clone()})) as u128));
if (((__nm_blt(t_1131.clone(), Big::S(0i64))) | (((__nm_blt(t_1132.clone(), Big::S(0i64))) | (((__nm_blt(t_1133.clone(), t_1131.clone())) | (__nm_blt(__nm_bsub(t_1133.clone(), t_1131.clone()), t_1132.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1134 = (((__nm_btos(t_1131.clone())) as u64)).wrapping_add(((__nm_btos(t_1132.clone())) as u64));
if ((((((__nm_sbound(&*{t_1130.clone()}, ((__nm_btos(t_1131.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1130.clone()}, t_1134)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1135 = __nm_sslice(&*{t_1130}, ((__nm_btos(t_1131)) as u64), ((__nm_btos(t_1132)) as u64));
t_1136 = Big::S(9i64);
t_1137 = Big::S(36i64);
t_1138 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1136.clone(), Big::S(0i64))) | (((__nm_blt(t_1137.clone(), Big::S(0i64))) | (((__nm_blt(t_1138.clone(), t_1136.clone())) | (__nm_blt(__nm_bsub(t_1138.clone(), t_1136.clone()), t_1137.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1139 = (((__nm_btos(t_1136.clone())) as u64)).wrapping_add(((__nm_btos(t_1137.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1136.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1139)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1140 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1136)) as u64), ((__nm_btos(t_1137)) as u64));
t_1141 = Big::S(9i64);
t_1142 = Big::S(4i64);
t_1143 = __nm_bofu(((__nm_sblen(&*{t_1140.clone()})) as u128));
if (((__nm_blt(t_1141.clone(), Big::S(0i64))) | (((__nm_blt(t_1142.clone(), Big::S(0i64))) | (((__nm_blt(t_1143.clone(), t_1141.clone())) | (__nm_blt(__nm_bsub(t_1143.clone(), t_1141.clone()), t_1142.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1144 = (((__nm_btos(t_1141.clone())) as u64)).wrapping_add(((__nm_btos(t_1142.clone())) as u64));
if ((((((__nm_sbound(&*{t_1140.clone()}, ((__nm_btos(t_1141.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1140.clone()}, t_1144)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1145 = __nm_sslice(&*{t_1140}, ((__nm_btos(t_1141)) as u64), ((__nm_btos(t_1142)) as u64));
t_1146 = __nm_cat(t_1135, &*{t_1145});
t_1147 = Big::S(9i64);
t_1148 = Big::S(36i64);
t_1149 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1147.clone(), Big::S(0i64))) | (((__nm_blt(t_1148.clone(), Big::S(0i64))) | (((__nm_blt(t_1149.clone(), t_1147.clone())) | (__nm_blt(__nm_bsub(t_1149.clone(), t_1147.clone()), t_1148.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1150 = (((__nm_btos(t_1147.clone())) as u64)).wrapping_add(((__nm_btos(t_1148.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1147.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1150)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1151 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1147)) as u64), ((__nm_btos(t_1148)) as u64));
t_1152 = Big::S(14i64);
t_1153 = Big::S(4i64);
t_1154 = __nm_bofu(((__nm_sblen(&*{t_1151.clone()})) as u128));
if (((__nm_blt(t_1152.clone(), Big::S(0i64))) | (((__nm_blt(t_1153.clone(), Big::S(0i64))) | (((__nm_blt(t_1154.clone(), t_1152.clone())) | (__nm_blt(__nm_bsub(t_1154.clone(), t_1152.clone()), t_1153.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1155 = (((__nm_btos(t_1152.clone())) as u64)).wrapping_add(((__nm_btos(t_1153.clone())) as u64));
if ((((((__nm_sbound(&*{t_1151.clone()}, ((__nm_btos(t_1152.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1151.clone()}, t_1155)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1156 = __nm_sslice(&*{t_1151}, ((__nm_btos(t_1152)) as u64), ((__nm_btos(t_1153)) as u64));
t_1157 = __nm_cat(t_1146, &*{t_1156});
t_1158 = Big::S(9i64);
t_1159 = Big::S(36i64);
t_1160 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1158.clone(), Big::S(0i64))) | (((__nm_blt(t_1159.clone(), Big::S(0i64))) | (((__nm_blt(t_1160.clone(), t_1158.clone())) | (__nm_blt(__nm_bsub(t_1160.clone(), t_1158.clone()), t_1159.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1161 = (((__nm_btos(t_1158.clone())) as u64)).wrapping_add(((__nm_btos(t_1159.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1158.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1161)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1162 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1158)) as u64), ((__nm_btos(t_1159)) as u64));
t_1163 = Big::S(19i64);
t_1164 = Big::S(4i64);
t_1165 = __nm_bofu(((__nm_sblen(&*{t_1162.clone()})) as u128));
if (((__nm_blt(t_1163.clone(), Big::S(0i64))) | (((__nm_blt(t_1164.clone(), Big::S(0i64))) | (((__nm_blt(t_1165.clone(), t_1163.clone())) | (__nm_blt(__nm_bsub(t_1165.clone(), t_1163.clone()), t_1164.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1166 = (((__nm_btos(t_1163.clone())) as u64)).wrapping_add(((__nm_btos(t_1164.clone())) as u64));
if ((((((__nm_sbound(&*{t_1162.clone()}, ((__nm_btos(t_1163.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1162.clone()}, t_1166)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1167 = __nm_sslice(&*{t_1162}, ((__nm_btos(t_1163)) as u64), ((__nm_btos(t_1164)) as u64));
t_1168 = __nm_cat(t_1157, &*{t_1167});
t_1169 = Big::S(9i64);
t_1170 = Big::S(36i64);
t_1171 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1169.clone(), Big::S(0i64))) | (((__nm_blt(t_1170.clone(), Big::S(0i64))) | (((__nm_blt(t_1171.clone(), t_1169.clone())) | (__nm_blt(__nm_bsub(t_1171.clone(), t_1169.clone()), t_1170.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1172 = (((__nm_btos(t_1169.clone())) as u64)).wrapping_add(((__nm_btos(t_1170.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1169.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1172)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1173 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1169)) as u64), ((__nm_btos(t_1170)) as u64));
t_1174 = Big::S(24i64);
t_1175 = Big::S(12i64);
t_1176 = __nm_bofu(((__nm_sblen(&*{t_1173.clone()})) as u128));
if (((__nm_blt(t_1174.clone(), Big::S(0i64))) | (((__nm_blt(t_1175.clone(), Big::S(0i64))) | (((__nm_blt(t_1176.clone(), t_1174.clone())) | (__nm_blt(__nm_bsub(t_1176.clone(), t_1174.clone()), t_1175.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1177 = (((__nm_btos(t_1174.clone())) as u64)).wrapping_add(((__nm_btos(t_1175.clone())) as u64));
if ((((((__nm_sbound(&*{t_1173.clone()}, ((__nm_btos(t_1174.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1173.clone()}, t_1177)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1178 = __nm_sslice(&*{t_1173}, ((__nm_btos(t_1174)) as u64), ((__nm_btos(t_1175)) as u64));
t_1179 = __nm_cat(t_1168, &*{t_1178});
t_1180 = k_std_str_lower_ascii_e68674d5(t_1179);
t_1181 = Big::S(16i64);
t_1182 = Big::S(4i64);
t_1183 = __nm_bofu(((__nm_sblen(&*{t_1180.clone()})) as u128));
if (((__nm_blt(t_1181.clone(), Big::S(0i64))) | (((__nm_blt(t_1182.clone(), Big::S(0i64))) | (((__nm_blt(t_1183.clone(), t_1181.clone())) | (__nm_blt(__nm_bsub(t_1183.clone(), t_1181.clone()), t_1182.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1184 = (((__nm_btos(t_1181.clone())) as u64)).wrapping_add(((__nm_btos(t_1182.clone())) as u64));
if ((((((__nm_sbound(&*{t_1180.clone()}, ((__nm_btos(t_1181.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1180.clone()}, t_1184)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1185 = __nm_sslice(&*{t_1180}, ((__nm_btos(t_1181)) as u64), ((__nm_btos(t_1182)) as u64));
t_1186 = __nm_cat(t_1125, &*{t_1185});
t_1187 = __nm_cat(t_1186, &*{"-"});
t_1188 = Big::S(9i64);
t_1189 = Big::S(36i64);
t_1190 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1188.clone(), Big::S(0i64))) | (((__nm_blt(t_1189.clone(), Big::S(0i64))) | (((__nm_blt(t_1190.clone(), t_1188.clone())) | (__nm_blt(__nm_bsub(t_1190.clone(), t_1188.clone()), t_1189.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1191 = (((__nm_btos(t_1188.clone())) as u64)).wrapping_add(((__nm_btos(t_1189.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1188.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1191)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1192 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1188)) as u64), ((__nm_btos(t_1189)) as u64));
t_1193 = Big::S(0i64);
t_1194 = Big::S(8i64);
t_1195 = __nm_bofu(((__nm_sblen(&*{t_1192.clone()})) as u128));
if (((__nm_blt(t_1193.clone(), Big::S(0i64))) | (((__nm_blt(t_1194.clone(), Big::S(0i64))) | (((__nm_blt(t_1195.clone(), t_1193.clone())) | (__nm_blt(__nm_bsub(t_1195.clone(), t_1193.clone()), t_1194.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1196 = (((__nm_btos(t_1193.clone())) as u64)).wrapping_add(((__nm_btos(t_1194.clone())) as u64));
if ((((((__nm_sbound(&*{t_1192.clone()}, ((__nm_btos(t_1193.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1192.clone()}, t_1196)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1197 = __nm_sslice(&*{t_1192}, ((__nm_btos(t_1193)) as u64), ((__nm_btos(t_1194)) as u64));
t_1198 = Big::S(9i64);
t_1199 = Big::S(36i64);
t_1200 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1198.clone(), Big::S(0i64))) | (((__nm_blt(t_1199.clone(), Big::S(0i64))) | (((__nm_blt(t_1200.clone(), t_1198.clone())) | (__nm_blt(__nm_bsub(t_1200.clone(), t_1198.clone()), t_1199.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1201 = (((__nm_btos(t_1198.clone())) as u64)).wrapping_add(((__nm_btos(t_1199.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1198.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1201)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1202 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1198)) as u64), ((__nm_btos(t_1199)) as u64));
t_1203 = Big::S(9i64);
t_1204 = Big::S(4i64);
t_1205 = __nm_bofu(((__nm_sblen(&*{t_1202.clone()})) as u128));
if (((__nm_blt(t_1203.clone(), Big::S(0i64))) | (((__nm_blt(t_1204.clone(), Big::S(0i64))) | (((__nm_blt(t_1205.clone(), t_1203.clone())) | (__nm_blt(__nm_bsub(t_1205.clone(), t_1203.clone()), t_1204.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1206 = (((__nm_btos(t_1203.clone())) as u64)).wrapping_add(((__nm_btos(t_1204.clone())) as u64));
if ((((((__nm_sbound(&*{t_1202.clone()}, ((__nm_btos(t_1203.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1202.clone()}, t_1206)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1207 = __nm_sslice(&*{t_1202}, ((__nm_btos(t_1203)) as u64), ((__nm_btos(t_1204)) as u64));
t_1208 = __nm_cat(t_1197, &*{t_1207});
t_1209 = Big::S(9i64);
t_1210 = Big::S(36i64);
t_1211 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1209.clone(), Big::S(0i64))) | (((__nm_blt(t_1210.clone(), Big::S(0i64))) | (((__nm_blt(t_1211.clone(), t_1209.clone())) | (__nm_blt(__nm_bsub(t_1211.clone(), t_1209.clone()), t_1210.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1212 = (((__nm_btos(t_1209.clone())) as u64)).wrapping_add(((__nm_btos(t_1210.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1209.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1212)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1213 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1209)) as u64), ((__nm_btos(t_1210)) as u64));
t_1214 = Big::S(14i64);
t_1215 = Big::S(4i64);
t_1216 = __nm_bofu(((__nm_sblen(&*{t_1213.clone()})) as u128));
if (((__nm_blt(t_1214.clone(), Big::S(0i64))) | (((__nm_blt(t_1215.clone(), Big::S(0i64))) | (((__nm_blt(t_1216.clone(), t_1214.clone())) | (__nm_blt(__nm_bsub(t_1216.clone(), t_1214.clone()), t_1215.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1217 = (((__nm_btos(t_1214.clone())) as u64)).wrapping_add(((__nm_btos(t_1215.clone())) as u64));
if ((((((__nm_sbound(&*{t_1213.clone()}, ((__nm_btos(t_1214.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1213.clone()}, t_1217)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1218 = __nm_sslice(&*{t_1213}, ((__nm_btos(t_1214)) as u64), ((__nm_btos(t_1215)) as u64));
t_1219 = __nm_cat(t_1208, &*{t_1218});
t_1220 = Big::S(9i64);
t_1221 = Big::S(36i64);
t_1222 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1220.clone(), Big::S(0i64))) | (((__nm_blt(t_1221.clone(), Big::S(0i64))) | (((__nm_blt(t_1222.clone(), t_1220.clone())) | (__nm_blt(__nm_bsub(t_1222.clone(), t_1220.clone()), t_1221.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1223 = (((__nm_btos(t_1220.clone())) as u64)).wrapping_add(((__nm_btos(t_1221.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1220.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1223)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1224 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1220)) as u64), ((__nm_btos(t_1221)) as u64));
t_1225 = Big::S(19i64);
t_1226 = Big::S(4i64);
t_1227 = __nm_bofu(((__nm_sblen(&*{t_1224.clone()})) as u128));
if (((__nm_blt(t_1225.clone(), Big::S(0i64))) | (((__nm_blt(t_1226.clone(), Big::S(0i64))) | (((__nm_blt(t_1227.clone(), t_1225.clone())) | (__nm_blt(__nm_bsub(t_1227.clone(), t_1225.clone()), t_1226.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1228 = (((__nm_btos(t_1225.clone())) as u64)).wrapping_add(((__nm_btos(t_1226.clone())) as u64));
if ((((((__nm_sbound(&*{t_1224.clone()}, ((__nm_btos(t_1225.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1224.clone()}, t_1228)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1229 = __nm_sslice(&*{t_1224}, ((__nm_btos(t_1225)) as u64), ((__nm_btos(t_1226)) as u64));
t_1230 = __nm_cat(t_1219, &*{t_1229});
t_1231 = Big::S(9i64);
t_1232 = Big::S(36i64);
t_1233 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1231.clone(), Big::S(0i64))) | (((__nm_blt(t_1232.clone(), Big::S(0i64))) | (((__nm_blt(t_1233.clone(), t_1231.clone())) | (__nm_blt(__nm_bsub(t_1233.clone(), t_1231.clone()), t_1232.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1234 = (((__nm_btos(t_1231.clone())) as u64)).wrapping_add(((__nm_btos(t_1232.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1231.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1234)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1235 = __nm_sslice(&*{t_6}, ((__nm_btos(t_1231)) as u64), ((__nm_btos(t_1232)) as u64));
t_1236 = Big::S(24i64);
t_1237 = Big::S(12i64);
t_1238 = __nm_bofu(((__nm_sblen(&*{t_1235.clone()})) as u128));
if (((__nm_blt(t_1236.clone(), Big::S(0i64))) | (((__nm_blt(t_1237.clone(), Big::S(0i64))) | (((__nm_blt(t_1238.clone(), t_1236.clone())) | (__nm_blt(__nm_bsub(t_1238.clone(), t_1236.clone()), t_1237.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1239 = (((__nm_btos(t_1236.clone())) as u64)).wrapping_add(((__nm_btos(t_1237.clone())) as u64));
if ((((((__nm_sbound(&*{t_1235.clone()}, ((__nm_btos(t_1236.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1235.clone()}, t_1239)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1240 = __nm_sslice(&*{t_1235}, ((__nm_btos(t_1236)) as u64), ((__nm_btos(t_1237)) as u64));
t_1241 = __nm_cat(t_1230, &*{t_1240});
t_1242 = k_std_str_lower_ascii_e68674d5(t_1241);
t_1243 = Big::S(20i64);
t_1244 = Big::S(12i64);
t_1245 = __nm_bofu(((__nm_sblen(&*{t_1242.clone()})) as u128));
if (((__nm_blt(t_1243.clone(), Big::S(0i64))) | (((__nm_blt(t_1244.clone(), Big::S(0i64))) | (((__nm_blt(t_1245.clone(), t_1243.clone())) | (__nm_blt(__nm_bsub(t_1245.clone(), t_1243.clone()), t_1244.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_1246 = (((__nm_btos(t_1243.clone())) as u64)).wrapping_add(((__nm_btos(t_1244.clone())) as u64));
if ((((((__nm_sbound(&*{t_1242.clone()}, ((__nm_btos(t_1243.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1242.clone()}, t_1246)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_1247 = __nm_sslice(&*{t_1242}, ((__nm_btos(t_1243)) as u64), ((__nm_btos(t_1244)) as u64));
t_1248 = __nm_cat(t_1187, &*{t_1247});
r_1249 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1248)) };
return r_1249;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o19(mut a3: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d, mut a1: Tstd_Option_fc93d43d, mut a4: Tstd_Option_fc93d43d, mut v_1278: Tstd_Option_349df6dc) -> Tstrata_types_Result_d86f8395 {
let mut r_1309: Tstrata_types_Result_35f0b83f;
let mut r_1437: Tstrata_types_Result_d86f8395;
let mut r_1439: Tstrata_types_Result_d86f8395;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1309 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_1279: Arc<Vec<Arc<String>>>;
v_1279 = __f0;
r_1309 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o20(v_1279);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1309;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35f0b83f::C0(__f0) => {
let mut v_1310: Tstd_Option_e11fcfff;
v_1310 = __f0;
r_1437 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o21(a0, a1, a4, v_1278, v_1310);
}
__nm_Tstrata_types_Result_35f0b83f::C1(__f0) => {
let mut v_1436: Arc<String>;
v_1436 = __f0;
r_1437 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1436)) };
}
_ => {
__nm_trap();
}
}
}
r_1439 = r_1437;
return r_1439;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o2(mut t_6: Arc<String>, mut v_10: Arc<Vec<Tstrata_types_SegmentId>>) -> Tstrata_types_Result_78445723 {
let mut t_11: u8;
let mut r_1256: Tstd_Option_ac72a09a;
let mut r_1262: Tstrata_types_Result_d3421c51;
let mut r_1266: Tstrata_types_Result_78445723;
let mut r_1268: Tstrata_types_Result_78445723;
t_11 = k_std_str_is_ascii_64b7761e(t_6.clone());
if (t_11) != 0 {
r_1256 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o3(t_6.clone());
} else {
r_1256 = __nm_ce976b50b3a22bcf2();
}
{ let __nm_s = r_1256;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_1257: Arc<String>;
let mut t_1258: Arc<String>;
t_1257 = k_strata_kernel_debug_str_366768f8(t_6);
t_1258 = __nm_cat(t_1257, &*{" is not a segment id"});
r_1262 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C1(t_1258)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1259: Arc<String>;
let mut t_1260: Tstrata_types_Uuid;
let mut t_1261: Tstrata_types_SegmentId;
v_1259 = __f0;
t_1260 = Tstrata_types_Uuid { f_0: v_1259 };
t_1261 = Tstrata_types_SegmentId { f_0: t_1260 };
r_1262 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C0(t_1261)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1262;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d3421c51::C0(__f0) => {
let mut v_1263: Tstrata_types_SegmentId;
let mut t_1264: Arc<Vec<Tstrata_types_SegmentId>>;
v_1263 = __f0;
t_1264 = { let mut __t = v_10; let __v = v_1263; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1266 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_1264)) };
}
__nm_Tstrata_types_Result_d3421c51::C1(__f0) => {
let mut v_1265: Arc<String>;
v_1265 = __f0;
r_1266 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1265)) };
}
_ => {
__nm_trap();
}
}
}
r_1268 = r_1266;
return r_1268;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o20(mut v_1279: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_35f0b83f {
let mut t_1280: Big;
let mut t_1281: Big;
let mut t_1282: u8;
let mut r_1308: Tstrata_types_Result_35f0b83f;
let mut r_1309: Tstrata_types_Result_35f0b83f;
t_1280 = __nm_bofu((((v_1279.len() as u64)) as u128));
t_1281 = Big::S(0i64);
t_1282 = __nm_beq(t_1280, t_1281);
if (t_1282) != 0 {
r_1308 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0();
} else {
let mut t_1283: Tstrata_types_Result_eb948ebf;
let mut t_1284: Tstrata_types_Result_eb948ebf;
let mut t_1286: u64;
let mut t_1287: u64;
let mut r_1307: Tstrata_types_Result_35f0b83f;
t_1283 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6();
t_1284 = t_1283;
t_1286 = 0u64;
t_1287 = (v_1279.len() as u64);
'l_L_1288: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_1285: Arc<String>;
let mut r_1300: Tstrata_types_Result_eb948ebf;
if ((((t_1286) >= (t_1287)) as u8)) != 0 {
break 'l_L_1288;
} else {
}
t_1285 = v_1279[__nm_ix(t_1286)].clone();
{ let __nm_s = t_1284;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
let mut v_1289: Arc<Vec<Tstrata_types_LedgerUnit>>;
let mut t_1290: Tstrata_types_Result_46ef12a2;
let mut r_1294: Tstrata_types_Result_142d2a70;
let mut r_1298: Tstrata_types_Result_eb948ebf;
v_1289 = __f0;
t_1290 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(t_1285);
{ let __nm_s = t_1290;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
let mut v_1291: Tstrata_types_LedgerUnit;
v_1291 = __f0;
r_1294 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C0(v_1291)) };
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
let mut v_1292: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_1293: Arc<String>;
v_1292 = __f0;
t_1293 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1292);
r_1294 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(t_1293)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1294;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
let mut v_1295: Tstrata_types_LedgerUnit;
let mut t_1296: Arc<Vec<Tstrata_types_LedgerUnit>>;
v_1295 = __f0;
t_1296 = { let mut __t = v_1289; let __v = v_1295; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1298 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_1296)) };
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_1297: Arc<String>;
v_1297 = __f0;
r_1298 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1297)) };
}
_ => {
__nm_trap();
}
}
}
r_1300 = r_1298;
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
let mut v_1299: Arc<String>;
v_1299 = __f0;
r_1300 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1299)) };
}
_ => {
__nm_trap();
}
}
}
t_1284 = r_1300;
t_1286 = (t_1286).wrapping_add(1u64);
}
{ let __nm_s = t_1284;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
let mut v_1301: Arc<Vec<Tstrata_types_LedgerUnit>>;
let mut t_1302: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
let mut t_1303: Tstd_Set_518d1d98;
let mut t_1304: Arc<Vec<Tstrata_types_LedgerUnit>>;
let mut t_1305: Tstd_Option_e11fcfff;
v_1301 = __f0;
t_1302 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_1303 = k_std_set_of_array_e20b57f9_u(t_1302, v_1301);
t_1304 = k_std_set_elements_107799d0(t_1303);
t_1305 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C1(t_1304)) };
r_1307 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_1305)) };
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
let mut v_1306: Arc<String>;
v_1306 = __f0;
r_1307 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(v_1306)) };
}
_ => {
__nm_trap();
}
}
}
r_1308 = r_1307;
}
r_1309 = r_1308;
return r_1309;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o21(mut a0: Tstd_Option_fc93d43d, mut a1: Tstd_Option_fc93d43d, mut a4: Tstd_Option_fc93d43d, mut v_1278: Tstd_Option_349df6dc, mut v_1310: Tstd_Option_e11fcfff) -> Tstrata_types_Result_d86f8395 {
let mut r_1337: Tstrata_types_Result_b7cb754b;
let mut r_1435: Tstrata_types_Result_d86f8395;
let mut r_1437: Tstrata_types_Result_d86f8395;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1337 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_1311: Arc<Vec<Arc<String>>>;
v_1311 = __f0;
r_1337 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o22(v_1311);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1337;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b7cb754b::C0(__f0) => {
let mut v_1338: Tstd_Option_d074abfb;
v_1338 = __f0;
r_1435 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o23(a1, a4, v_1338, v_1278, v_1310);
}
__nm_Tstrata_types_Result_b7cb754b::C1(__f0) => {
let mut v_1434: Arc<String>;
v_1434 = __f0;
r_1435 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1434)) };
}
_ => {
__nm_trap();
}
}
}
r_1437 = r_1435;
return r_1437;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o22(mut v_1311: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_b7cb754b {
let mut t_1312: Tstrata_types_Result_1842ade8;
let mut t_1313: Tstrata_types_Result_1842ade8;
let mut t_1315: u64;
let mut t_1316: u64;
let mut r_1336: Tstrata_types_Result_b7cb754b;
let mut r_1337: Tstrata_types_Result_b7cb754b;
t_1312 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79();
t_1313 = t_1312;
t_1315 = 0u64;
t_1316 = (v_1311.len() as u64);
'l_L_1317: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_1314: Arc<String>;
let mut r_1329: Tstrata_types_Result_1842ade8;
if ((((t_1315) >= (t_1316)) as u8)) != 0 {
break 'l_L_1317;
} else {
}
t_1314 = v_1311[__nm_ix(t_1315)].clone();
{ let __nm_s = t_1313;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
let mut v_1318: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_1319: Tstrata_types_Result_7a93bc8b;
let mut r_1323: Tstrata_types_Result_b458f903;
let mut r_1327: Tstrata_types_Result_1842ade8;
v_1318 = __f0;
t_1319 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_1314);
{ let __nm_s = t_1319;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_1320: Tstrata_types_ObjectTypeId;
v_1320 = __f0;
r_1323 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C0(v_1320)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
let mut v_1321: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_1322: Arc<String>;
v_1321 = __f0;
t_1322 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1321);
r_1323 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(t_1322)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1323;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_1324: Tstrata_types_ObjectTypeId;
let mut t_1325: Arc<Vec<Tstrata_types_ObjectTypeId>>;
v_1324 = __f0;
t_1325 = { let mut __t = v_1318; let __v = v_1324; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1327 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_1325)) };
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_1326: Arc<String>;
v_1326 = __f0;
r_1327 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1326)) };
}
_ => {
__nm_trap();
}
}
}
r_1329 = r_1327;
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
let mut v_1328: Arc<String>;
v_1328 = __f0;
r_1329 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1328)) };
}
_ => {
__nm_trap();
}
}
}
t_1313 = r_1329;
t_1315 = (t_1315).wrapping_add(1u64);
}
{ let __nm_s = t_1313;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
let mut v_1330: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_1331: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1332: Tstd_Set_ea0251ef;
let mut t_1333: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_1334: Tstd_Option_d074abfb;
v_1330 = __f0;
t_1331 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1332 = k_std_set_of_array_d9fc5f50_u(t_1331, v_1330);
t_1333 = k_std_set_elements_f0e6db89(t_1332);
t_1334 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C1(t_1333)) };
r_1336 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_1334)) };
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
let mut v_1335: Arc<String>;
v_1335 = __f0;
r_1336 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C1(v_1335)) };
}
_ => {
__nm_trap();
}
}
}
r_1337 = r_1336;
return r_1337;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o23(mut a1: Tstd_Option_fc93d43d, mut a4: Tstd_Option_fc93d43d, mut v_1338: Tstd_Option_d074abfb, mut v_1278: Tstd_Option_349df6dc, mut v_1310: Tstd_Option_e11fcfff) -> Tstrata_types_Result_d86f8395 {
let mut r_1396: Tstrata_types_Result_c0ed982e;
let mut r_1433: Tstrata_types_Result_d86f8395;
let mut r_1435: Tstrata_types_Result_d86f8395;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1396 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_1339: Arc<Vec<Arc<String>>>;
v_1339 = __f0;
r_1396 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o24(v_1339);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1396;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c0ed982e::C0(__f0) => {
let mut v_1397: Tstd_Option_c8025b52;
v_1397 = __f0;
r_1433 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o25(a4, v_1338, v_1397, v_1278, v_1310);
}
__nm_Tstrata_types_Result_c0ed982e::C1(__f0) => {
let mut v_1432: Arc<String>;
v_1432 = __f0;
r_1433 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1432)) };
}
_ => {
__nm_trap();
}
}
}
r_1435 = r_1433;
return r_1435;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o24(mut v_1339: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_c0ed982e {
let mut t_1340: Tstrata_types_Result_35d47933;
let mut t_1341: Tstrata_types_Result_35d47933;
let mut t_1343: u64;
let mut t_1344: u64;
let mut r_1395: Tstrata_types_Result_c0ed982e;
let mut r_1396: Tstrata_types_Result_c0ed982e;
t_1340 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a();
t_1341 = t_1340;
t_1343 = 0u64;
t_1344 = (v_1339.len() as u64);
'l_L_1345: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_1342: Arc<String>;
let mut r_1388: Tstrata_types_Result_35d47933;
if ((((t_1343) >= (t_1344)) as u8)) != 0 {
break 'l_L_1345;
} else {
}
t_1342 = v_1339[__nm_ix(t_1343)].clone();
{ let __nm_s = t_1341;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
let mut v_1346: Arc<Vec<Tstrata_types_EventKind>>;
let mut t_1347: Tstrata_types_Result_e73f096c;
let mut r_1382: Tstrata_types_Result_e510a056;
let mut r_1386: Tstrata_types_Result_35d47933;
v_1346 = __f0;
t_1347 = k_strata_kernel_model_EventKind_new_6678b2bb(t_1342.clone());
{ let __nm_s = t_1347;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e73f096c::C0(__f0) => {
let mut v_1348: Tstrata_types_EventKind;
let mut t_1349: u8;
let mut r_1376: Tstrata_types_Result_e510a056;
v_1348 = __f0;
t_1349 = k_std_str_starts_with_27c40306_u(t_1342.clone(), __nm_t340d8d1f9b483108());
if (t_1349) != 0 {
let mut t_1350: Arc<String>;
let mut t_1351: Arc<String>;
let mut t_1352: Arc<String>;
t_1350 = k_strata_kernel_debug_str_366768f8(t_1342);
t_1351 = __nm_cat(__nm_t38bd3b52cd4a0dfa(), &*{t_1350});
t_1352 = __nm_cat(t_1351, &*{" is declared by the tenant, and the kernel has no declare-event-kind or emit-event, so no tenant kind is emitted"});
r_1376 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1352)) };
} else {
let mut t_1355: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_1356: Arc<Vec<Arc<String>>>;
let mut t_1357: u8;
let mut r_1375: Tstrata_types_Result_e510a056;
t_1355 = { let __c0 = t_1342.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_1353(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_1356 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1357 = k_std_array_any_2cbde623_u(t_1355, t_1356);
if (t_1357) != 0 {
r_1375 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C0(v_1348)) };
} else {
let mut t_1358: Arc<String>;
let mut t_1359: Arc<String>;
let mut t_1360: Arc<String>;
let mut t_1361: Arc<Vec<Arc<String>>>;
let mut t_1362: Tstd_Option_ac72a09a;
let mut t_1363: Tstd_Option_ac72a09a;
let mut t_1365: u64;
let mut t_1366: u64;
let mut r_1373: Arc<String>;
let mut t_1374: Arc<String>;
t_1358 = k_strata_kernel_debug_str_366768f8(t_1342);
t_1359 = __nm_cat(__nm_t38bd3b52cd4a0dfa(), &*{t_1358});
t_1360 = __nm_cat(t_1359, &*{" is not emitted; the kinds are "});
t_1361 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1362 = __nm_ce976b50b3a22bcf2();
t_1363 = t_1362;
t_1365 = 0u64;
t_1366 = (t_1361.len() as u64);
'l_L_1367: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_1364: Arc<String>;
let mut r_1371: Tstd_Option_ac72a09a;
if ((((t_1365) >= (t_1366)) as u8)) != 0 {
break 'l_L_1367;
} else {
}
t_1364 = t_1361[__nm_ix(t_1365)].clone();
{ let __nm_s = t_1363;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1371 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1364)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1368: Arc<String>;
let mut t_1369: Arc<String>;
let mut t_1370: Arc<String>;
v_1368 = __f0;
t_1369 = __nm_cat(v_1368, &*{", "});
t_1370 = __nm_cat(t_1369, &*{t_1364});
r_1371 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1370)) };
}
_ => {
__nm_trap();
}
}
}
t_1363 = r_1371;
t_1365 = (t_1365).wrapping_add(1u64);
}
{ let __nm_s = t_1363;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1373 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1372: Arc<String>;
v_1372 = __f0;
r_1373 = v_1372;
}
_ => {
__nm_trap();
}
}
}
t_1374 = __nm_cat(t_1360, &*{r_1373});
r_1375 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1374)) };
}
r_1376 = r_1375;
}
r_1382 = r_1376;
}
__nm_Tstrata_types_Result_e73f096c::C1(__f0) => {
let mut v_1377: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_1378: Arc<String>;
let mut t_1379: Arc<String>;
let mut t_1380: Arc<String>;
let mut t_1381: Arc<String>;
v_1377 = __f0;
t_1378 = k_strata_kernel_debug_str_366768f8(t_1342);
t_1379 = __nm_cat(t_1378, &*{" is not an event kind: "});
t_1380 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1377);
t_1381 = __nm_cat(t_1379, &*{t_1380});
r_1382 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1381)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1382;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e510a056::C0(__f0) => {
let mut v_1383: Tstrata_types_EventKind;
let mut t_1384: Arc<Vec<Tstrata_types_EventKind>>;
v_1383 = __f0;
t_1384 = { let mut __t = v_1346; let __v = v_1383; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1386 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_1384)) };
}
__nm_Tstrata_types_Result_e510a056::C1(__f0) => {
let mut v_1385: Arc<String>;
v_1385 = __f0;
r_1386 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C1(v_1385)) };
}
_ => {
__nm_trap();
}
}
}
r_1388 = r_1386;
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
let mut v_1387: Arc<String>;
v_1387 = __f0;
r_1388 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C1(v_1387)) };
}
_ => {
__nm_trap();
}
}
}
t_1341 = r_1388;
t_1343 = (t_1343).wrapping_add(1u64);
}
{ let __nm_s = t_1341;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
let mut v_1389: Arc<Vec<Tstrata_types_EventKind>>;
let mut t_1390: Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>;
let mut t_1391: Tstd_Set_e3297a79;
let mut t_1392: Arc<Vec<Tstrata_types_EventKind>>;
let mut t_1393: Tstd_Option_c8025b52;
v_1389 = __f0;
t_1390 = { (Arc::new(move |_a0: Tstrata_types_EventKind| -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering> { k_strata_types_EventKind_cmp_9d83016f(_a0) }) as Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>) };
t_1391 = k_std_set_of_array_3ee1c7aa_u(t_1390, v_1389);
t_1392 = k_std_set_elements_0b8e40ca(t_1391);
t_1393 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C1(t_1392)) };
r_1395 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_1393)) };
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
let mut v_1394: Arc<String>;
v_1394 = __f0;
r_1395 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C1(v_1394)) };
}
_ => {
__nm_trap();
}
}
}
r_1396 = r_1395;
return r_1396;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o25(mut a4: Tstd_Option_fc93d43d, mut v_1338: Tstd_Option_d074abfb, mut v_1397: Tstd_Option_c8025b52, mut v_1278: Tstd_Option_349df6dc, mut v_1310: Tstd_Option_e11fcfff) -> Tstrata_types_Result_d86f8395 {
let mut r_1427: Tstrata_types_Result_ec18d034;
let mut r_1431: Tstrata_types_Result_d86f8395;
let mut r_1433: Tstrata_types_Result_d86f8395;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1427 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_1398: Arc<Vec<Arc<String>>>;
let mut t_1399: Tstrata_types_Result_e190b6db;
let mut t_1400: Tstrata_types_Result_e190b6db;
let mut t_1402: u64;
let mut t_1403: u64;
let mut r_1426: Tstrata_types_Result_ec18d034;
v_1398 = __f0;
t_1399 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46();
t_1400 = t_1399;
t_1402 = 0u64;
t_1403 = (v_1398.len() as u64);
'l_L_1404: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
let mut t_1401: Arc<String>;
let mut r_1419: Tstrata_types_Result_e190b6db;
if ((((t_1402) >= (t_1403)) as u8)) != 0 {
break 'l_L_1404;
} else {
}
t_1401 = v_1398[__nm_ix(t_1402)].clone();
{ let __nm_s = t_1400;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_1405: Arc<Vec<Arc<String>>>;
let mut t_1406: Big;
let mut t_1407: Big;
let mut t_1408: u8;
let mut t_1409: Big;
let mut t_1410: Big;
let mut t_1411: u8;
let mut t_1412: u8;
let mut r_1413: Tstrata_types_Result_bf59562b;
let mut r_1417: Tstrata_types_Result_e190b6db;
v_1405 = __f0;
t_1406 = k_std_str_char_len_96e96389(t_1401.clone());
t_1407 = Big::S(0i64);
t_1408 = __nm_beq(t_1406, t_1407);
t_1409 = Big::S(96i64);
t_1410 = k_std_str_char_len_96e96389(t_1401.clone());
t_1411 = __nm_blt(t_1409, t_1410);
t_1412 = ((t_1408) | (t_1411));
if (t_1412) != 0 {
r_1413 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03();
} else {
r_1413 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1401)) };
}
{ let __nm_s = r_1413;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1414: Arc<String>;
let mut t_1415: Arc<Vec<Arc<String>>>;
v_1414 = __f0;
t_1415 = { let mut __t = v_1405; let __v = v_1414; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1417 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_1415)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_1416: Arc<String>;
v_1416 = __f0;
r_1417 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1416)) };
}
_ => {
__nm_trap();
}
}
}
r_1419 = r_1417;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_1418: Arc<String>;
v_1418 = __f0;
r_1419 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1418)) };
}
_ => {
__nm_trap();
}
}
}
t_1400 = r_1419;
t_1402 = (t_1402).wrapping_add(1u64);
}
{ let __nm_s = t_1400;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_1420: Arc<Vec<Arc<String>>>;
let mut t_1421: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1422: Tstd_Set_284063f7;
let mut t_1423: Arc<Vec<Arc<String>>>;
let mut t_1424: Tstd_Option_fc93d43d;
v_1420 = __f0;
t_1421 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1422 = k_std_set_of_array_7ceb5b19_u(t_1421, v_1420);
t_1423 = k_std_set_elements_d9bfcab4(t_1422);
t_1424 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_1423)) };
r_1426 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_1424)) };
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_1425: Arc<String>;
v_1425 = __f0;
r_1426 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C1(v_1425)) };
}
_ => {
__nm_trap();
}
}
}
r_1427 = r_1426;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1427;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ec18d034::C0(__f0) => {
let mut v_1428: Tstd_Option_fc93d43d;
let mut t_1429: Tstrata_types_Selector;
v_1428 = __f0;
t_1429 = Tstrata_types_Selector { f_0: v_1338, f_1: v_1397, f_2: v_1278, f_3: v_1310, f_4: v_1428 };
r_1431 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C0(t_1429)) };
}
__nm_Tstrata_types_Result_ec18d034::C1(__f0) => {
let mut v_1430: Arc<String>;
v_1430 = __f0;
r_1431 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1430)) };
}
_ => {
__nm_trap();
}
}
}
r_1433 = r_1431;
return r_1433;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o3(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_1255: Tstd_Option_ac72a09a;
let mut r_1256: Tstd_Option_ac72a09a;
t_12 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
t_13 = Big::S(32i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
r_1255 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o4(t_6);
} else {
r_1255 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o5(t_6);
}
r_1256 = r_1255;
return r_1256;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o4(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_38: Arc<dyn Fn(u8) -> u8>;
let mut t_39: Arc<Vec<u8>>;
let mut t_40: u8;
let mut r_79: Tstd_Option_ac72a09a;
let mut r_1255: Tstd_Option_ac72a09a;
t_38 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_15(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_39 = k_std_str_bytes_33c0a508(t_6.clone());
t_40 = k_std_array_all_2c953a97_u(t_38, t_39);
if (t_40) != 0 {
let mut t_41: Arc<String>;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: u64;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Big;
let mut t_50: Big;
let mut t_51: Big;
let mut t_52: u64;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Big;
let mut t_58: Big;
let mut t_59: Big;
let mut t_60: u64;
let mut t_61: Arc<String>;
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
let mut t_72: Arc<String>;
let mut t_73: Big;
let mut t_74: Big;
let mut t_75: Big;
let mut t_76: u64;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
t_41 = k_std_str_lower_ascii_e68674d5(t_6.clone());
t_42 = Big::S(0i64);
t_43 = Big::S(8i64);
t_44 = __nm_bofu(((__nm_sblen(&*{t_41.clone()})) as u128));
if (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), t_42.clone())) | (__nm_blt(__nm_bsub(t_44.clone(), t_42.clone()), t_43.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_45 = (((__nm_btos(t_42.clone())) as u64)).wrapping_add(((__nm_btos(t_43.clone())) as u64));
if ((((((__nm_sbound(&*{t_41.clone()}, ((__nm_btos(t_42.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_41.clone()}, t_45)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_46 = __nm_sslice(&*{t_41}, ((__nm_btos(t_42)) as u64), ((__nm_btos(t_43)) as u64));
t_47 = __nm_cat(t_46, &*{"-"});
t_48 = k_std_str_lower_ascii_e68674d5(t_6.clone());
t_49 = Big::S(8i64);
t_50 = Big::S(4i64);
t_51 = __nm_bofu(((__nm_sblen(&*{t_48.clone()})) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), t_49.clone())) | (__nm_blt(__nm_bsub(t_51.clone(), t_49.clone()), t_50.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_52 = (((__nm_btos(t_49.clone())) as u64)).wrapping_add(((__nm_btos(t_50.clone())) as u64));
if ((((((__nm_sbound(&*{t_48.clone()}, ((__nm_btos(t_49.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_48.clone()}, t_52)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_53 = __nm_sslice(&*{t_48}, ((__nm_btos(t_49)) as u64), ((__nm_btos(t_50)) as u64));
t_54 = __nm_cat(t_47, &*{t_53});
t_55 = __nm_cat(t_54, &*{"-"});
t_56 = k_std_str_lower_ascii_e68674d5(t_6.clone());
t_57 = Big::S(12i64);
t_58 = Big::S(4i64);
t_59 = __nm_bofu(((__nm_sblen(&*{t_56.clone()})) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), Big::S(0i64))) | (((__nm_blt(t_59.clone(), t_57.clone())) | (__nm_blt(__nm_bsub(t_59.clone(), t_57.clone()), t_58.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_60 = (((__nm_btos(t_57.clone())) as u64)).wrapping_add(((__nm_btos(t_58.clone())) as u64));
if ((((((__nm_sbound(&*{t_56.clone()}, ((__nm_btos(t_57.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_56.clone()}, t_60)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_61 = __nm_sslice(&*{t_56}, ((__nm_btos(t_57)) as u64), ((__nm_btos(t_58)) as u64));
t_62 = __nm_cat(t_55, &*{t_61});
t_63 = __nm_cat(t_62, &*{"-"});
t_64 = k_std_str_lower_ascii_e68674d5(t_6.clone());
t_65 = Big::S(16i64);
t_66 = Big::S(4i64);
t_67 = __nm_bofu(((__nm_sblen(&*{t_64.clone()})) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (((__nm_blt(t_66.clone(), Big::S(0i64))) | (((__nm_blt(t_67.clone(), t_65.clone())) | (__nm_blt(__nm_bsub(t_67.clone(), t_65.clone()), t_66.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_68 = (((__nm_btos(t_65.clone())) as u64)).wrapping_add(((__nm_btos(t_66.clone())) as u64));
if ((((((__nm_sbound(&*{t_64.clone()}, ((__nm_btos(t_65.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_64.clone()}, t_68)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_69 = __nm_sslice(&*{t_64}, ((__nm_btos(t_65)) as u64), ((__nm_btos(t_66)) as u64));
t_70 = __nm_cat(t_63, &*{t_69});
t_71 = __nm_cat(t_70, &*{"-"});
t_72 = k_std_str_lower_ascii_e68674d5(t_6);
t_73 = Big::S(20i64);
t_74 = Big::S(12i64);
t_75 = __nm_bofu(((__nm_sblen(&*{t_72.clone()})) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), t_73.clone())) | (__nm_blt(__nm_bsub(t_75.clone(), t_73.clone()), t_74.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_76 = (((__nm_btos(t_73.clone())) as u64)).wrapping_add(((__nm_btos(t_74.clone())) as u64));
if ((((((__nm_sbound(&*{t_72.clone()}, ((__nm_btos(t_73.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_72.clone()}, t_76)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_77 = __nm_sslice(&*{t_72}, ((__nm_btos(t_73)) as u64), ((__nm_btos(t_74)) as u64));
t_78 = __nm_cat(t_71, &*{t_77});
r_79 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_78)) };
} else {
r_79 = __nm_ce976b50b3a22bcf2();
}
r_1255 = r_79;
return r_1255;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o5(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: u8;
let mut r_1254: Tstd_Option_ac72a09a;
let mut r_1255: Tstd_Option_ac72a09a;
t_80 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
t_81 = Big::S(36i64);
t_82 = __nm_beq(t_80, t_81);
if (t_82) != 0 {
r_1254 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o6(t_6);
} else {
r_1254 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o9(t_6);
}
r_1255 = r_1254;
return r_1255;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o6(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_83: Big;
let mut t_84: Big;
let mut t_85: u8;
let mut t_86: Big;
let mut t_87: Big;
let mut t_88: u8;
let mut t_89: Big;
let mut t_90: Big;
let mut t_91: u8;
let mut t_92: Big;
let mut t_93: Big;
let mut t_94: u8;
let mut t_95: u8;
let mut t_96: Big;
let mut t_97: Big;
let mut t_98: u8;
let mut t_99: Big;
let mut t_100: Big;
let mut t_101: u8;
let mut t_102: u8;
let mut t_103: Big;
let mut t_104: Big;
let mut t_105: u8;
let mut t_106: Big;
let mut t_107: Big;
let mut t_108: u8;
let mut t_109: u8;
let mut r_349: Tstd_Option_ac72a09a;
let mut r_1254: Tstd_Option_ac72a09a;
t_83 = Big::S(8i64);
t_84 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_83.clone(), Big::S(0i64))) | (__nm_ble(t_84, t_83.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_85 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_83)) as u64));
t_86 = __nm_bofu(((t_85) as u128));
t_87 = Big::S(45i64);
t_88 = __nm_beq(t_86, t_87);
t_89 = Big::S(13i64);
t_90 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_89.clone(), Big::S(0i64))) | (__nm_ble(t_90, t_89.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_91 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_89)) as u64));
t_92 = __nm_bofu(((t_91) as u128));
t_93 = Big::S(45i64);
t_94 = __nm_beq(t_92, t_93);
t_95 = ((t_88) & (t_94));
t_96 = Big::S(18i64);
t_97 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_96.clone(), Big::S(0i64))) | (__nm_ble(t_97, t_96.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_98 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_96)) as u64));
t_99 = __nm_bofu(((t_98) as u128));
t_100 = Big::S(45i64);
t_101 = __nm_beq(t_99, t_100);
t_102 = ((t_95) & (t_101));
t_103 = Big::S(23i64);
t_104 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_103.clone(), Big::S(0i64))) | (__nm_ble(t_104, t_103.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.byteAt: index out of range"});
} else {
}
t_105 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_103)) as u64));
t_106 = __nm_bofu(((t_105) as u128));
t_107 = Big::S(45i64);
t_108 = __nm_beq(t_106, t_107);
t_109 = ((t_102) & (t_108));
if (t_109) != 0 {
r_349 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o7(t_6);
} else {
r_349 = __nm_ce976b50b3a22bcf2();
}
r_1254 = r_349;
return r_1254;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o7(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_133: Arc<dyn Fn(u8) -> u8>;
let mut t_134: Big;
let mut t_135: Big;
let mut t_136: Big;
let mut t_137: u64;
let mut t_138: Arc<String>;
let mut t_139: Big;
let mut t_140: Big;
let mut t_141: Big;
let mut t_142: u64;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Big;
let mut t_146: Big;
let mut t_147: Big;
let mut t_148: u64;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Big;
let mut t_152: Big;
let mut t_153: Big;
let mut t_154: u64;
let mut t_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: Big;
let mut t_158: Big;
let mut t_159: Big;
let mut t_160: u64;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<Vec<u8>>;
let mut t_164: u8;
let mut r_348: Tstd_Option_ac72a09a;
let mut r_349: Tstd_Option_ac72a09a;
t_133 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_110(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_134 = Big::S(0i64);
t_135 = Big::S(8i64);
t_136 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_134.clone(), Big::S(0i64))) | (((__nm_blt(t_135.clone(), Big::S(0i64))) | (((__nm_blt(t_136.clone(), t_134.clone())) | (__nm_blt(__nm_bsub(t_136.clone(), t_134.clone()), t_135.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_137 = (((__nm_btos(t_134.clone())) as u64)).wrapping_add(((__nm_btos(t_135.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_134.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_137)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_138 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_134)) as u64), ((__nm_btos(t_135)) as u64));
t_139 = Big::S(9i64);
t_140 = Big::S(4i64);
t_141 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_139.clone(), Big::S(0i64))) | (((__nm_blt(t_140.clone(), Big::S(0i64))) | (((__nm_blt(t_141.clone(), t_139.clone())) | (__nm_blt(__nm_bsub(t_141.clone(), t_139.clone()), t_140.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_142 = (((__nm_btos(t_139.clone())) as u64)).wrapping_add(((__nm_btos(t_140.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_139.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_142)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_143 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_139)) as u64), ((__nm_btos(t_140)) as u64));
t_144 = __nm_cat(t_138, &*{t_143});
t_145 = Big::S(14i64);
t_146 = Big::S(4i64);
t_147 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_145.clone(), Big::S(0i64))) | (((__nm_blt(t_146.clone(), Big::S(0i64))) | (((__nm_blt(t_147.clone(), t_145.clone())) | (__nm_blt(__nm_bsub(t_147.clone(), t_145.clone()), t_146.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_148 = (((__nm_btos(t_145.clone())) as u64)).wrapping_add(((__nm_btos(t_146.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_145.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_148)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_149 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_145)) as u64), ((__nm_btos(t_146)) as u64));
t_150 = __nm_cat(t_144, &*{t_149});
t_151 = Big::S(19i64);
t_152 = Big::S(4i64);
t_153 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_151.clone(), Big::S(0i64))) | (((__nm_blt(t_152.clone(), Big::S(0i64))) | (((__nm_blt(t_153.clone(), t_151.clone())) | (__nm_blt(__nm_bsub(t_153.clone(), t_151.clone()), t_152.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_154 = (((__nm_btos(t_151.clone())) as u64)).wrapping_add(((__nm_btos(t_152.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_151.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_154)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_155 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_151)) as u64), ((__nm_btos(t_152)) as u64));
t_156 = __nm_cat(t_150, &*{t_155});
t_157 = Big::S(24i64);
t_158 = Big::S(12i64);
t_159 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_157.clone(), Big::S(0i64))) | (((__nm_blt(t_158.clone(), Big::S(0i64))) | (((__nm_blt(t_159.clone(), t_157.clone())) | (__nm_blt(__nm_bsub(t_159.clone(), t_157.clone()), t_158.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_160 = (((__nm_btos(t_157.clone())) as u64)).wrapping_add(((__nm_btos(t_158.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_157.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_160)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_161 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_157)) as u64), ((__nm_btos(t_158)) as u64));
t_162 = __nm_cat(t_156, &*{t_161});
t_163 = k_std_str_bytes_33c0a508(t_162);
t_164 = k_std_array_all_2c953a97_u(t_133, t_163);
if (t_164) != 0 {
r_348 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o8(t_6);
} else {
r_348 = __nm_ce976b50b3a22bcf2();
}
r_349 = r_348;
return r_349;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o8(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_165: Big;
let mut t_166: Big;
let mut t_167: Big;
let mut t_168: u64;
let mut t_169: Arc<String>;
let mut t_170: Big;
let mut t_171: Big;
let mut t_172: Big;
let mut t_173: u64;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Big;
let mut t_177: Big;
let mut t_178: Big;
let mut t_179: u64;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
let mut t_182: Big;
let mut t_183: Big;
let mut t_184: Big;
let mut t_185: u64;
let mut t_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Big;
let mut t_189: Big;
let mut t_190: Big;
let mut t_191: u64;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Big;
let mut t_196: Big;
let mut t_197: Big;
let mut t_198: u64;
let mut t_199: Arc<String>;
let mut t_200: Arc<String>;
let mut t_201: Big;
let mut t_202: Big;
let mut t_203: Big;
let mut t_204: u64;
let mut t_205: Arc<String>;
let mut t_206: Big;
let mut t_207: Big;
let mut t_208: Big;
let mut t_209: u64;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Big;
let mut t_213: Big;
let mut t_214: Big;
let mut t_215: u64;
let mut t_216: Arc<String>;
let mut t_217: Arc<String>;
let mut t_218: Big;
let mut t_219: Big;
let mut t_220: Big;
let mut t_221: u64;
let mut t_222: Arc<String>;
let mut t_223: Arc<String>;
let mut t_224: Big;
let mut t_225: Big;
let mut t_226: Big;
let mut t_227: u64;
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Arc<String>;
let mut t_231: Big;
let mut t_232: Big;
let mut t_233: Big;
let mut t_234: u64;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Big;
let mut t_239: Big;
let mut t_240: Big;
let mut t_241: u64;
let mut t_242: Arc<String>;
let mut t_243: Big;
let mut t_244: Big;
let mut t_245: Big;
let mut t_246: u64;
let mut t_247: Arc<String>;
let mut t_248: Arc<String>;
let mut t_249: Big;
let mut t_250: Big;
let mut t_251: Big;
let mut t_252: u64;
let mut t_253: Arc<String>;
let mut t_254: Arc<String>;
let mut t_255: Big;
let mut t_256: Big;
let mut t_257: Big;
let mut t_258: u64;
let mut t_259: Arc<String>;
let mut t_260: Arc<String>;
let mut t_261: Big;
let mut t_262: Big;
let mut t_263: Big;
let mut t_264: u64;
let mut t_265: Arc<String>;
let mut t_266: Arc<String>;
let mut t_267: Arc<String>;
let mut t_268: Big;
let mut t_269: Big;
let mut t_270: Big;
let mut t_271: u64;
let mut t_272: Arc<String>;
let mut t_273: Arc<String>;
let mut t_274: Arc<String>;
let mut t_275: Big;
let mut t_276: Big;
let mut t_277: Big;
let mut t_278: u64;
let mut t_279: Arc<String>;
let mut t_280: Big;
let mut t_281: Big;
let mut t_282: Big;
let mut t_283: u64;
let mut t_284: Arc<String>;
let mut t_285: Arc<String>;
let mut t_286: Big;
let mut t_287: Big;
let mut t_288: Big;
let mut t_289: u64;
let mut t_290: Arc<String>;
let mut t_291: Arc<String>;
let mut t_292: Big;
let mut t_293: Big;
let mut t_294: Big;
let mut t_295: u64;
let mut t_296: Arc<String>;
let mut t_297: Arc<String>;
let mut t_298: Big;
let mut t_299: Big;
let mut t_300: Big;
let mut t_301: u64;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Big;
let mut t_306: Big;
let mut t_307: Big;
let mut t_308: u64;
let mut t_309: Arc<String>;
let mut t_310: Arc<String>;
let mut t_311: Arc<String>;
let mut t_312: Big;
let mut t_313: Big;
let mut t_314: Big;
let mut t_315: u64;
let mut t_316: Arc<String>;
let mut t_317: Big;
let mut t_318: Big;
let mut t_319: Big;
let mut t_320: u64;
let mut t_321: Arc<String>;
let mut t_322: Arc<String>;
let mut t_323: Big;
let mut t_324: Big;
let mut t_325: Big;
let mut t_326: u64;
let mut t_327: Arc<String>;
let mut t_328: Arc<String>;
let mut t_329: Big;
let mut t_330: Big;
let mut t_331: Big;
let mut t_332: u64;
let mut t_333: Arc<String>;
let mut t_334: Arc<String>;
let mut t_335: Big;
let mut t_336: Big;
let mut t_337: Big;
let mut t_338: u64;
let mut t_339: Arc<String>;
let mut t_340: Arc<String>;
let mut t_341: Arc<String>;
let mut t_342: Big;
let mut t_343: Big;
let mut t_344: Big;
let mut t_345: u64;
let mut t_346: Arc<String>;
let mut t_347: Arc<String>;
let mut r_348: Tstd_Option_ac72a09a;
t_165 = Big::S(0i64);
t_166 = Big::S(8i64);
t_167 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_165.clone(), Big::S(0i64))) | (((__nm_blt(t_166.clone(), Big::S(0i64))) | (((__nm_blt(t_167.clone(), t_165.clone())) | (__nm_blt(__nm_bsub(t_167.clone(), t_165.clone()), t_166.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_168 = (((__nm_btos(t_165.clone())) as u64)).wrapping_add(((__nm_btos(t_166.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_165.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_168)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_169 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_165)) as u64), ((__nm_btos(t_166)) as u64));
t_170 = Big::S(9i64);
t_171 = Big::S(4i64);
t_172 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_170.clone(), Big::S(0i64))) | (((__nm_blt(t_171.clone(), Big::S(0i64))) | (((__nm_blt(t_172.clone(), t_170.clone())) | (__nm_blt(__nm_bsub(t_172.clone(), t_170.clone()), t_171.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_173 = (((__nm_btos(t_170.clone())) as u64)).wrapping_add(((__nm_btos(t_171.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_170.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_173)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_174 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_170)) as u64), ((__nm_btos(t_171)) as u64));
t_175 = __nm_cat(t_169, &*{t_174});
t_176 = Big::S(14i64);
t_177 = Big::S(4i64);
t_178 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_176.clone(), Big::S(0i64))) | (((__nm_blt(t_177.clone(), Big::S(0i64))) | (((__nm_blt(t_178.clone(), t_176.clone())) | (__nm_blt(__nm_bsub(t_178.clone(), t_176.clone()), t_177.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_179 = (((__nm_btos(t_176.clone())) as u64)).wrapping_add(((__nm_btos(t_177.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_176.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_179)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_180 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_176)) as u64), ((__nm_btos(t_177)) as u64));
t_181 = __nm_cat(t_175, &*{t_180});
t_182 = Big::S(19i64);
t_183 = Big::S(4i64);
t_184 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_182.clone(), Big::S(0i64))) | (((__nm_blt(t_183.clone(), Big::S(0i64))) | (((__nm_blt(t_184.clone(), t_182.clone())) | (__nm_blt(__nm_bsub(t_184.clone(), t_182.clone()), t_183.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_185 = (((__nm_btos(t_182.clone())) as u64)).wrapping_add(((__nm_btos(t_183.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_182.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_185)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_186 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_182)) as u64), ((__nm_btos(t_183)) as u64));
t_187 = __nm_cat(t_181, &*{t_186});
t_188 = Big::S(24i64);
t_189 = Big::S(12i64);
t_190 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_188.clone(), Big::S(0i64))) | (((__nm_blt(t_189.clone(), Big::S(0i64))) | (((__nm_blt(t_190.clone(), t_188.clone())) | (__nm_blt(__nm_bsub(t_190.clone(), t_188.clone()), t_189.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_191 = (((__nm_btos(t_188.clone())) as u64)).wrapping_add(((__nm_btos(t_189.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_188.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_191)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_192 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_188)) as u64), ((__nm_btos(t_189)) as u64));
t_193 = __nm_cat(t_187, &*{t_192});
t_194 = k_std_str_lower_ascii_e68674d5(t_193);
t_195 = Big::S(0i64);
t_196 = Big::S(8i64);
t_197 = __nm_bofu(((__nm_sblen(&*{t_194.clone()})) as u128));
if (((__nm_blt(t_195.clone(), Big::S(0i64))) | (((__nm_blt(t_196.clone(), Big::S(0i64))) | (((__nm_blt(t_197.clone(), t_195.clone())) | (__nm_blt(__nm_bsub(t_197.clone(), t_195.clone()), t_196.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_198 = (((__nm_btos(t_195.clone())) as u64)).wrapping_add(((__nm_btos(t_196.clone())) as u64));
if ((((((__nm_sbound(&*{t_194.clone()}, ((__nm_btos(t_195.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_194.clone()}, t_198)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_199 = __nm_sslice(&*{t_194}, ((__nm_btos(t_195)) as u64), ((__nm_btos(t_196)) as u64));
t_200 = __nm_cat(t_199, &*{"-"});
t_201 = Big::S(0i64);
t_202 = Big::S(8i64);
t_203 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_201.clone(), Big::S(0i64))) | (((__nm_blt(t_202.clone(), Big::S(0i64))) | (((__nm_blt(t_203.clone(), t_201.clone())) | (__nm_blt(__nm_bsub(t_203.clone(), t_201.clone()), t_202.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_204 = (((__nm_btos(t_201.clone())) as u64)).wrapping_add(((__nm_btos(t_202.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_201.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_204)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_205 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_201)) as u64), ((__nm_btos(t_202)) as u64));
t_206 = Big::S(9i64);
t_207 = Big::S(4i64);
t_208 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_206.clone(), Big::S(0i64))) | (((__nm_blt(t_207.clone(), Big::S(0i64))) | (((__nm_blt(t_208.clone(), t_206.clone())) | (__nm_blt(__nm_bsub(t_208.clone(), t_206.clone()), t_207.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_209 = (((__nm_btos(t_206.clone())) as u64)).wrapping_add(((__nm_btos(t_207.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_206.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_209)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_210 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_206)) as u64), ((__nm_btos(t_207)) as u64));
t_211 = __nm_cat(t_205, &*{t_210});
t_212 = Big::S(14i64);
t_213 = Big::S(4i64);
t_214 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_212.clone(), Big::S(0i64))) | (((__nm_blt(t_213.clone(), Big::S(0i64))) | (((__nm_blt(t_214.clone(), t_212.clone())) | (__nm_blt(__nm_bsub(t_214.clone(), t_212.clone()), t_213.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_215 = (((__nm_btos(t_212.clone())) as u64)).wrapping_add(((__nm_btos(t_213.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_212.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_215)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_216 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_212)) as u64), ((__nm_btos(t_213)) as u64));
t_217 = __nm_cat(t_211, &*{t_216});
t_218 = Big::S(19i64);
t_219 = Big::S(4i64);
t_220 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_218.clone(), Big::S(0i64))) | (((__nm_blt(t_219.clone(), Big::S(0i64))) | (((__nm_blt(t_220.clone(), t_218.clone())) | (__nm_blt(__nm_bsub(t_220.clone(), t_218.clone()), t_219.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_221 = (((__nm_btos(t_218.clone())) as u64)).wrapping_add(((__nm_btos(t_219.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_218.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_221)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_222 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_218)) as u64), ((__nm_btos(t_219)) as u64));
t_223 = __nm_cat(t_217, &*{t_222});
t_224 = Big::S(24i64);
t_225 = Big::S(12i64);
t_226 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_224.clone(), Big::S(0i64))) | (((__nm_blt(t_225.clone(), Big::S(0i64))) | (((__nm_blt(t_226.clone(), t_224.clone())) | (__nm_blt(__nm_bsub(t_226.clone(), t_224.clone()), t_225.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_227 = (((__nm_btos(t_224.clone())) as u64)).wrapping_add(((__nm_btos(t_225.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_224.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_227)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_228 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_224)) as u64), ((__nm_btos(t_225)) as u64));
t_229 = __nm_cat(t_223, &*{t_228});
t_230 = k_std_str_lower_ascii_e68674d5(t_229);
t_231 = Big::S(8i64);
t_232 = Big::S(4i64);
t_233 = __nm_bofu(((__nm_sblen(&*{t_230.clone()})) as u128));
if (((__nm_blt(t_231.clone(), Big::S(0i64))) | (((__nm_blt(t_232.clone(), Big::S(0i64))) | (((__nm_blt(t_233.clone(), t_231.clone())) | (__nm_blt(__nm_bsub(t_233.clone(), t_231.clone()), t_232.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_234 = (((__nm_btos(t_231.clone())) as u64)).wrapping_add(((__nm_btos(t_232.clone())) as u64));
if ((((((__nm_sbound(&*{t_230.clone()}, ((__nm_btos(t_231.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_230.clone()}, t_234)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_235 = __nm_sslice(&*{t_230}, ((__nm_btos(t_231)) as u64), ((__nm_btos(t_232)) as u64));
t_236 = __nm_cat(t_200, &*{t_235});
t_237 = __nm_cat(t_236, &*{"-"});
t_238 = Big::S(0i64);
t_239 = Big::S(8i64);
t_240 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_238.clone(), Big::S(0i64))) | (((__nm_blt(t_239.clone(), Big::S(0i64))) | (((__nm_blt(t_240.clone(), t_238.clone())) | (__nm_blt(__nm_bsub(t_240.clone(), t_238.clone()), t_239.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_241 = (((__nm_btos(t_238.clone())) as u64)).wrapping_add(((__nm_btos(t_239.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_238.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_241)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_242 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_238)) as u64), ((__nm_btos(t_239)) as u64));
t_243 = Big::S(9i64);
t_244 = Big::S(4i64);
t_245 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_243.clone(), Big::S(0i64))) | (((__nm_blt(t_244.clone(), Big::S(0i64))) | (((__nm_blt(t_245.clone(), t_243.clone())) | (__nm_blt(__nm_bsub(t_245.clone(), t_243.clone()), t_244.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_246 = (((__nm_btos(t_243.clone())) as u64)).wrapping_add(((__nm_btos(t_244.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_243.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_246)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_247 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_243)) as u64), ((__nm_btos(t_244)) as u64));
t_248 = __nm_cat(t_242, &*{t_247});
t_249 = Big::S(14i64);
t_250 = Big::S(4i64);
t_251 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_249.clone(), Big::S(0i64))) | (((__nm_blt(t_250.clone(), Big::S(0i64))) | (((__nm_blt(t_251.clone(), t_249.clone())) | (__nm_blt(__nm_bsub(t_251.clone(), t_249.clone()), t_250.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_252 = (((__nm_btos(t_249.clone())) as u64)).wrapping_add(((__nm_btos(t_250.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_249.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_252)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_253 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_249)) as u64), ((__nm_btos(t_250)) as u64));
t_254 = __nm_cat(t_248, &*{t_253});
t_255 = Big::S(19i64);
t_256 = Big::S(4i64);
t_257 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_255.clone(), Big::S(0i64))) | (((__nm_blt(t_256.clone(), Big::S(0i64))) | (((__nm_blt(t_257.clone(), t_255.clone())) | (__nm_blt(__nm_bsub(t_257.clone(), t_255.clone()), t_256.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_258 = (((__nm_btos(t_255.clone())) as u64)).wrapping_add(((__nm_btos(t_256.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_255.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_258)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_259 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_255)) as u64), ((__nm_btos(t_256)) as u64));
t_260 = __nm_cat(t_254, &*{t_259});
t_261 = Big::S(24i64);
t_262 = Big::S(12i64);
t_263 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_261.clone(), Big::S(0i64))) | (((__nm_blt(t_262.clone(), Big::S(0i64))) | (((__nm_blt(t_263.clone(), t_261.clone())) | (__nm_blt(__nm_bsub(t_263.clone(), t_261.clone()), t_262.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_264 = (((__nm_btos(t_261.clone())) as u64)).wrapping_add(((__nm_btos(t_262.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_261.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_264)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_265 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_261)) as u64), ((__nm_btos(t_262)) as u64));
t_266 = __nm_cat(t_260, &*{t_265});
t_267 = k_std_str_lower_ascii_e68674d5(t_266);
t_268 = Big::S(12i64);
t_269 = Big::S(4i64);
t_270 = __nm_bofu(((__nm_sblen(&*{t_267.clone()})) as u128));
if (((__nm_blt(t_268.clone(), Big::S(0i64))) | (((__nm_blt(t_269.clone(), Big::S(0i64))) | (((__nm_blt(t_270.clone(), t_268.clone())) | (__nm_blt(__nm_bsub(t_270.clone(), t_268.clone()), t_269.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_271 = (((__nm_btos(t_268.clone())) as u64)).wrapping_add(((__nm_btos(t_269.clone())) as u64));
if ((((((__nm_sbound(&*{t_267.clone()}, ((__nm_btos(t_268.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_267.clone()}, t_271)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_272 = __nm_sslice(&*{t_267}, ((__nm_btos(t_268)) as u64), ((__nm_btos(t_269)) as u64));
t_273 = __nm_cat(t_237, &*{t_272});
t_274 = __nm_cat(t_273, &*{"-"});
t_275 = Big::S(0i64);
t_276 = Big::S(8i64);
t_277 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_275.clone(), Big::S(0i64))) | (((__nm_blt(t_276.clone(), Big::S(0i64))) | (((__nm_blt(t_277.clone(), t_275.clone())) | (__nm_blt(__nm_bsub(t_277.clone(), t_275.clone()), t_276.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_278 = (((__nm_btos(t_275.clone())) as u64)).wrapping_add(((__nm_btos(t_276.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_275.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_278)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_279 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_275)) as u64), ((__nm_btos(t_276)) as u64));
t_280 = Big::S(9i64);
t_281 = Big::S(4i64);
t_282 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_280.clone(), Big::S(0i64))) | (((__nm_blt(t_281.clone(), Big::S(0i64))) | (((__nm_blt(t_282.clone(), t_280.clone())) | (__nm_blt(__nm_bsub(t_282.clone(), t_280.clone()), t_281.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_283 = (((__nm_btos(t_280.clone())) as u64)).wrapping_add(((__nm_btos(t_281.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_280.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_283)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_284 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_280)) as u64), ((__nm_btos(t_281)) as u64));
t_285 = __nm_cat(t_279, &*{t_284});
t_286 = Big::S(14i64);
t_287 = Big::S(4i64);
t_288 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_286.clone(), Big::S(0i64))) | (((__nm_blt(t_287.clone(), Big::S(0i64))) | (((__nm_blt(t_288.clone(), t_286.clone())) | (__nm_blt(__nm_bsub(t_288.clone(), t_286.clone()), t_287.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_289 = (((__nm_btos(t_286.clone())) as u64)).wrapping_add(((__nm_btos(t_287.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_286.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_289)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_290 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_286)) as u64), ((__nm_btos(t_287)) as u64));
t_291 = __nm_cat(t_285, &*{t_290});
t_292 = Big::S(19i64);
t_293 = Big::S(4i64);
t_294 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_292.clone(), Big::S(0i64))) | (((__nm_blt(t_293.clone(), Big::S(0i64))) | (((__nm_blt(t_294.clone(), t_292.clone())) | (__nm_blt(__nm_bsub(t_294.clone(), t_292.clone()), t_293.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_295 = (((__nm_btos(t_292.clone())) as u64)).wrapping_add(((__nm_btos(t_293.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_292.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_295)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_296 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_292)) as u64), ((__nm_btos(t_293)) as u64));
t_297 = __nm_cat(t_291, &*{t_296});
t_298 = Big::S(24i64);
t_299 = Big::S(12i64);
t_300 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_298.clone(), Big::S(0i64))) | (((__nm_blt(t_299.clone(), Big::S(0i64))) | (((__nm_blt(t_300.clone(), t_298.clone())) | (__nm_blt(__nm_bsub(t_300.clone(), t_298.clone()), t_299.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_301 = (((__nm_btos(t_298.clone())) as u64)).wrapping_add(((__nm_btos(t_299.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_298.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_301)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_302 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_298)) as u64), ((__nm_btos(t_299)) as u64));
t_303 = __nm_cat(t_297, &*{t_302});
t_304 = k_std_str_lower_ascii_e68674d5(t_303);
t_305 = Big::S(16i64);
t_306 = Big::S(4i64);
t_307 = __nm_bofu(((__nm_sblen(&*{t_304.clone()})) as u128));
if (((__nm_blt(t_305.clone(), Big::S(0i64))) | (((__nm_blt(t_306.clone(), Big::S(0i64))) | (((__nm_blt(t_307.clone(), t_305.clone())) | (__nm_blt(__nm_bsub(t_307.clone(), t_305.clone()), t_306.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_308 = (((__nm_btos(t_305.clone())) as u64)).wrapping_add(((__nm_btos(t_306.clone())) as u64));
if ((((((__nm_sbound(&*{t_304.clone()}, ((__nm_btos(t_305.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_304.clone()}, t_308)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_309 = __nm_sslice(&*{t_304}, ((__nm_btos(t_305)) as u64), ((__nm_btos(t_306)) as u64));
t_310 = __nm_cat(t_274, &*{t_309});
t_311 = __nm_cat(t_310, &*{"-"});
t_312 = Big::S(0i64);
t_313 = Big::S(8i64);
t_314 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_312.clone(), Big::S(0i64))) | (((__nm_blt(t_313.clone(), Big::S(0i64))) | (((__nm_blt(t_314.clone(), t_312.clone())) | (__nm_blt(__nm_bsub(t_314.clone(), t_312.clone()), t_313.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_315 = (((__nm_btos(t_312.clone())) as u64)).wrapping_add(((__nm_btos(t_313.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_312.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_315)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_316 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_312)) as u64), ((__nm_btos(t_313)) as u64));
t_317 = Big::S(9i64);
t_318 = Big::S(4i64);
t_319 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_317.clone(), Big::S(0i64))) | (((__nm_blt(t_318.clone(), Big::S(0i64))) | (((__nm_blt(t_319.clone(), t_317.clone())) | (__nm_blt(__nm_bsub(t_319.clone(), t_317.clone()), t_318.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_320 = (((__nm_btos(t_317.clone())) as u64)).wrapping_add(((__nm_btos(t_318.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_317.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_320)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_321 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_317)) as u64), ((__nm_btos(t_318)) as u64));
t_322 = __nm_cat(t_316, &*{t_321});
t_323 = Big::S(14i64);
t_324 = Big::S(4i64);
t_325 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_323.clone(), Big::S(0i64))) | (((__nm_blt(t_324.clone(), Big::S(0i64))) | (((__nm_blt(t_325.clone(), t_323.clone())) | (__nm_blt(__nm_bsub(t_325.clone(), t_323.clone()), t_324.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_326 = (((__nm_btos(t_323.clone())) as u64)).wrapping_add(((__nm_btos(t_324.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_323.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_326)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_327 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_323)) as u64), ((__nm_btos(t_324)) as u64));
t_328 = __nm_cat(t_322, &*{t_327});
t_329 = Big::S(19i64);
t_330 = Big::S(4i64);
t_331 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_329.clone(), Big::S(0i64))) | (((__nm_blt(t_330.clone(), Big::S(0i64))) | (((__nm_blt(t_331.clone(), t_329.clone())) | (__nm_blt(__nm_bsub(t_331.clone(), t_329.clone()), t_330.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_332 = (((__nm_btos(t_329.clone())) as u64)).wrapping_add(((__nm_btos(t_330.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_329.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_332)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_333 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_329)) as u64), ((__nm_btos(t_330)) as u64));
t_334 = __nm_cat(t_328, &*{t_333});
t_335 = Big::S(24i64);
t_336 = Big::S(12i64);
t_337 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_335.clone(), Big::S(0i64))) | (((__nm_blt(t_336.clone(), Big::S(0i64))) | (((__nm_blt(t_337.clone(), t_335.clone())) | (__nm_blt(__nm_bsub(t_337.clone(), t_335.clone()), t_336.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_338 = (((__nm_btos(t_335.clone())) as u64)).wrapping_add(((__nm_btos(t_336.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_335.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_338)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_339 = __nm_sslice(&*{t_6}, ((__nm_btos(t_335)) as u64), ((__nm_btos(t_336)) as u64));
t_340 = __nm_cat(t_334, &*{t_339});
t_341 = k_std_str_lower_ascii_e68674d5(t_340);
t_342 = Big::S(20i64);
t_343 = Big::S(12i64);
t_344 = __nm_bofu(((__nm_sblen(&*{t_341.clone()})) as u128));
if (((__nm_blt(t_342.clone(), Big::S(0i64))) | (((__nm_blt(t_343.clone(), Big::S(0i64))) | (((__nm_blt(t_344.clone(), t_342.clone())) | (__nm_blt(__nm_bsub(t_344.clone(), t_342.clone()), t_343.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: range out of bounds"});
} else {
}
t_345 = (((__nm_btos(t_342.clone())) as u64)).wrapping_add(((__nm_btos(t_343.clone())) as u64));
if ((((((__nm_sbound(&*{t_341.clone()}, ((__nm_btos(t_342.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_341.clone()}, t_345)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{"str.slice: not on character boundaries"});
} else {
}
t_346 = __nm_sslice(&*{t_341}, ((__nm_btos(t_342)) as u64), ((__nm_btos(t_343)) as u64));
t_347 = __nm_cat(t_311, &*{t_346});
r_348 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_347)) };
return r_348;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_o9(mut t_6: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_350: Big;
let mut t_351: Big;
let mut t_352: u8;
let mut r_1253: Tstd_Option_ac72a09a;
let mut r_1254: Tstd_Option_ac72a09a;
t_350 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
t_351 = Big::S(38i64);
t_352 = __nm_beq(t_350, t_351);
if (t_352) != 0 {
r_1253 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o10(t_6);
} else {
r_1253 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_o14(t_6);
}
r_1254 = r_1253;
return r_1254;
}

pub fn k_strata_substrate_subscribe_admit_51644478(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9> { k_strata_substrate_subscribe_admit_51644478_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>>) };
}

fn k_strata_substrate_subscribe_admit_51644478_kc095a93d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_substrate_subscribe_admit_51644478_kc095a93d() -> Tstrata_types_Result_bf6b37d9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_admit_51644478_kc095a93d, k_strata_substrate_subscribe_admit_51644478_kc095a93d__nm_init)) }

pub fn k_strata_substrate_subscribe_admit_51644478_l_0(mut cp_7: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9> {
return { let __c0 = a0; let __c1 = cp_7; (Arc::new(move |_a0: Tstrata_types_Selector| -> Tstrata_types_Result_bf6b37d9 { k_strata_substrate_subscribe_admit_51644478_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>) };
}

pub fn k_strata_substrate_subscribe_admit_51644478_l_1(mut cp_3: Tstrata_types_Principal, mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9 {
let mut r_6: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d074abfb::C0 => {
r_6 = k_strata_substrate_subscribe_admit_51644478_kc095a93d();
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
let mut v_2: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_5: Big;
v_2 = __f0;
t_5 = Big::S(0i64);
r_6 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u(v_2, cp_3, cp_4, t_5);
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_substrate_subscribe_admit_51644478_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9 {
let mut r_2: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = a2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d074abfb::C0 => {
r_2 = k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67();
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_1: Big;
v_0 = __f0;
t_1 = Big::S(0i64);
r_2 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u(v_0, a1, a0, t_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67() -> Tstrata_types_Result_bf6b37d9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67, k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67__nm_init)) }

pub fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u(mut a0: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_TenantState, mut a3: Big) -> Tstrata_types_Result_bf6b37d9 {
'l_tail: loop {
__nm_tick("strata.substrate.subscribe.admit/loop0");
let mut t_0: Big;
let mut t_1: u8;
let mut r_22: Tstrata_types_Result_bf6b37d9;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_blt(a3.clone(), t_0);
if (t_1) != 0 {
let mut t_2: Big;
let mut x_3: Tstrata_types_ObjectTypeId;
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_5: Tstd_Map_8000f1a8;
let mut t_6: u8;
let mut r_21: Tstrata_types_Result_bf6b37d9;
t_2 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a3.clone(), Big::S(0i64))) | (__nm_ble(t_2, a3.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.admit/loop0", &*{"array: out of bounds"});
} else {
}
x_3 = a0[__nm_ix(((__nm_btos(a3.clone())) as u64))].clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = a2.f_5.f_1.clone();
t_6 = k_std_map_has_603daa88_u(t_4, t_5, x_3.clone());
if (t_6) != 0 {
let mut t_7: Tstrata_types_Action;
let mut t_8: Tstrata_types_Resource;
let mut t_9: u8;
let mut r_16: Tstrata_types_Result_bf6b37d9;
t_7 = __nm_cd8553772cad69445();
t_8 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(x_3.clone())) };
t_9 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a2.clone(), a1.clone(), t_7, t_8);
if (t_9) != 0 {
let mut t_10: Big;
let mut t_11: Big;
let mut tcp_a0: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut tcp_a1: Tstrata_types_Principal;
let mut tcp_a2: Tstrata_types_TenantState;
let mut tcp_a3: Big;
t_10 = Big::S(1i64);
t_11 = __nm_badd(a3, t_10);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = t_11;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_12: Tstrata_types_ErrorKind;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_DomainError;
t_12 = __nm_ceea6a5980335ab30();
t_13 = __nm_cat(__nm_tf14f2c6d8553700d(), &*{x_3.f_0});
t_14 = __nm_cat(t_13, &*{" have no audience that includes the subscriber"});
t_15 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_14);
r_16 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_15)) };
}
r_21 = r_16;
} else {
let mut t_17: Tstrata_types_ErrorKind;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Tstrata_types_DomainError;
t_17 = __nm_ceea6a5980335ab30();
t_18 = __nm_cat(__nm_tf14f2c6d8553700d(), &*{x_3.f_0});
t_19 = __nm_cat(t_18, &*{" have no audience that includes the subscriber"});
t_20 = k_strata_kernel_intent_DomainError_new_996df661_u(t_17, t_19);
r_21 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_20)) };
}
r_22 = r_21;
} else {
r_22 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238();
}
return r_22;
}
}

fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238() -> Tstrata_types_Result_bf6b37d9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238, k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238__nm_init)) }

pub fn k_strata_substrate_subscribe_emitted_kinds_35f865e0(mut a0: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_substrate_subscribe_emitted_kinds_35f865e0_kc2f9104a();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_substrate_subscribe_kebab_88d355f9(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_2 = Arc::new(Vec::<Arc<String>>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.substrate.subscribe.emitted_kinds");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_substrate_subscribe_emitted_kinds_35f865e0_kc2f9104a__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Arc<Vec<Arc<String>>>;
let mut t_8: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_ta5ad84e101e4adfa(); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_t890c384fa424a1a5(); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = __nm_ta3432418326b9f53(); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = __nm_t44350ce2d7a707f9(); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = __nm_t577917295f94ade8(); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = __nm_t09b3936de12d307c(); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = __nm_t4839a9292f6bad97(); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = __nm_t5632ba301e238e87(); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
return { let mut __t = t_8; let __v = __nm_t2f0c6ab781347b76(); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
}

pub fn k_strata_substrate_subscribe_emitted_kinds_35f865e0_kc2f9104a() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_emitted_kinds_35f865e0_kc2f9104a, k_strata_substrate_subscribe_emitted_kinds_35f865e0_kc2f9104a__nm_init)) }

pub fn k_strata_substrate_subscribe_kebab_88d355f9(mut a0: Arc<String>) -> Arc<String> {
let mut x_0: Arc<Vec<u32>>;
let mut t_1: Tstd_Tuple2_4b9ecb9a;
let mut t_2: Tstd_Tuple2_4b9ecb9a;
let mut t_4: u64;
let mut t_5: u64;
let mut x_28: Tstd_Tuple2_4b9ecb9a;
x_0 = k_std_str_chars_34ebed42(a0);
t_1 = k_strata_substrate_subscribe_kebab_88d355f9_k228ef986();
t_2 = t_1;
t_4 = 0u64;
t_5 = (x_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.subscribe.kebab");
let mut t_3: u32;
let mut t_7: u8;
let mut r_27: Tstd_Tuple2_4b9ecb9a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = x_0[__nm_ix(t_4)].clone();
t_7 = k_std_char_is_ascii_upper_b365f6bf(t_3);
if (t_7) != 0 {
let mut t_8: Big;
let mut t_9: u8;
let mut r_19: Tstd_Tuple2_4b9ecb9a;
t_8 = Big::S(0i64);
t_9 = __nm_blt(t_8, t_2.f_1.clone());
if (t_9) != 0 {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Big;
let mut t_14: Big;
t_10 = __nm_cat(t_2.f_0, &*{"-"});
t_11 = k_std_char_to_lowercase_a5a47ab2(t_3);
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = Big::S(1i64);
t_14 = __nm_badd(t_2.f_1, t_13);
r_19 = Tstd_Tuple2_4b9ecb9a { f_0: t_12, f_1: t_14 };
} else {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Big;
let mut t_18: Big;
t_15 = k_std_char_to_lowercase_a5a47ab2(t_3);
t_16 = __nm_cat(t_2.f_0, &*{t_15});
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_2.f_1, t_17);
r_19 = Tstd_Tuple2_4b9ecb9a { f_0: t_16, f_1: t_18 };
}
r_27 = r_19;
} else {
let mut t_20: Arc<Vec<Big>>;
let mut t_21: Big;
let mut t_22: Arc<Vec<Big>>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Big;
let mut t_26: Big;
t_20 = k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82();
t_21 = k_std_char_code_b1b749bb(t_3);
t_22 = { let mut __t = t_20; let __v = t_21; __nm_push("strata.substrate.subscribe.kebab", &mut __t, __v); __t };
t_23 = k_std_unicode_encode_7dd1ca56(t_22);
t_24 = __nm_cat(t_2.f_0, &*{t_23});
t_25 = Big::S(1i64);
t_26 = __nm_badd(t_2.f_1, t_25);
r_27 = Tstd_Tuple2_4b9ecb9a { f_0: t_24, f_1: t_26 };
}
t_2 = r_27;
t_4 = (t_4).wrapping_add(1u64);
}
x_28 = t_2;
return x_28.f_0;
}

fn k_strata_substrate_subscribe_kebab_88d355f9_k228ef986__nm_init() -> Tstd_Tuple2_4b9ecb9a {
let mut t_0: Big;
t_0 = Big::S(0i64);
return Tstd_Tuple2_4b9ecb9a { f_0: __nm_t3776096e9733584b(), f_1: t_0 };
}

pub fn k_strata_substrate_subscribe_kebab_88d355f9_k228ef986() -> Tstd_Tuple2_4b9ecb9a { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_kebab_88d355f9_k228ef986, k_strata_substrate_subscribe_kebab_88d355f9_k228ef986__nm_init)) }

fn k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82, k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82__nm_init)) }

pub fn k_strata_substrate_subscribe_kind_of_e1c74888(mut a0: Tstrata_types_EventBody) -> Arc<String> {
let mut r_26: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(__nm_ta5ad84e101e4adfa());
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(__nm_t890c384fa424a1a5());
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(__nm_ta3432418326b9f53());
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(__nm_t44350ce2d7a707f9());
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(__nm_t577917295f94ade8());
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(__nm_t09b3936de12d307c());
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(__nm_t4839a9292f6bad97());
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(__nm_t5632ba301e238e87());
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(__nm_t2f0c6ab781347b76());
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> { k_strata_substrate_subscribe_notice_9b3ad2f7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>>) };
}

fn k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb__nm_init() -> Tstrata_types_Coverage {
let mut t_0: Tstd_Set_434a496e;
t_0 = k_std_set_empty_e303dcfe();
return Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_0)) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb() -> Tstrata_types_Coverage { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb, k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb__nm_init)) }

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_0(mut cp_10: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_10; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_notice_9b3ad2f7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_1(mut cp_8: Tstrata_types_TenantState, mut cp_9: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_notice_9b3ad2f7_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_Selector, mut a0: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut t_4: Tstrata_types_Coverage;
let mut t_5: Tstrata_kernel_rules_Lookup;
t_4 = k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb();
t_5 = Tstrata_kernel_rules_Lookup { f_0: cp_3, f_1: t_4 };
return k_strata_substrate_subscribe_notice_with_f586b1a7_u(t_5, cp_6, cp_7, a0);
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut t_0: Tstrata_types_Coverage;
let mut t_1: Tstrata_kernel_rules_Lookup;
t_0 = k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478();
t_1 = Tstrata_kernel_rules_Lookup { f_0: a0, f_1: t_0 };
return k_strata_substrate_subscribe_notice_with_f586b1a7_u(t_1, a1, a2, a3);
}

fn k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478__nm_init() -> Tstrata_types_Coverage {
let mut t_0: Tstd_Set_434a496e;
t_0 = k_std_set_empty_e303dcfe();
return Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_0)) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478() -> Tstrata_types_Coverage { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478, k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478__nm_init)) }

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> { k_strata_substrate_subscribe_notice_in_5d135ff3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_0(mut cp_11: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_11; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_notice_in_5d135ff3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_1(mut cp_9: Tstrata_types_State, mut cp_10: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_9; let __c1 = cp_10; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_notice_in_5d135ff3_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_2(mut cp_3: Tstrata_types_State, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_Selector, mut a0: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut r_8: Tstd_Option_01c4cef1;
{ let __nm_s = cp_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_8 = __nm_cf288f347f726d25e();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_4: Tstrata_types_TenantState;
let mut t_5: Tstrata_kernel_rules_Lookup;
v_4 = __f0;
t_5 = Tstrata_kernel_rules_Lookup { f_0: v_4, f_1: cp_3.f_2 };
r_8 = k_strata_substrate_subscribe_notice_with_f586b1a7_u(t_5, cp_6, cp_7, a0);
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut r_2: Tstd_Option_01c4cef1;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_2 = __nm_cf288f347f726d25e();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_0: Tstrata_types_TenantState;
let mut t_1: Tstrata_kernel_rules_Lookup;
v_0 = __f0;
t_1 = Tstrata_kernel_rules_Lookup { f_0: v_0, f_1: a0.f_2 };
r_2 = k_strata_substrate_subscribe_notice_with_f586b1a7_u(t_1, a1, a2, a3);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut x_7: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>;
let mut x_16: Arc<dyn Fn(Tstrata_types_Record) -> u8>;
let mut t_17: Tstrata_types_TenantId;
let mut t_18: u8;
let mut t_19: u8;
let mut r_108: Tstd_Option_01c4cef1;
x_7 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
x_16 = { let __c0 = a0.clone(); let __c1 = a1.clone(); let __c2 = a3.f_3.clone(); (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_8(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_17 = a0.f_0.f_0.clone();
t_18 = k_strata_types_TenantId_eq_dc38ce95_u(a3.f_0.clone(), t_17);
t_19 = ((t_18) ^ (1u8));
if (t_19) != 0 {
r_108 = __nm_cf288f347f726d25e();
} else {
let mut t_20: u8;
let mut t_21: u8;
let mut r_107: Tstd_Option_01c4cef1;
t_20 = k_strata_substrate_subscribe_Selector_admi_6ca3aded_u(a2, a3.clone());
t_21 = ((t_20) ^ (1u8));
if (t_21) != 0 {
r_107 = __nm_cf288f347f726d25e();
} else {
let mut r_106: Tstd_Option_01c4cef1;
{ let __nm_s = a3.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
let mut v_23: Tstrata_types_SchemaVersion;
let mut t_26: Tstrata_substrate_subscribe_Notice;
v_23 = __f0;
t_26 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C2(v_23.f_0)) };
r_106 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_26)) };
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
let mut v_27: Tstrata_types_PrincipalId;
let mut r_37: u8;
let mut x_38: u8;
let mut r_40: u8;
let mut x_41: u8;
let mut t_42: u8;
let mut r_43: Tstd_Option_01c4cef1;
v_27 = __f0;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_29: Tstrata_types_PrincipalId;
let mut t_30: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_31: Tstd_Map_b4c7e4e8;
let mut t_32: Tstd_Option_c3522f9c;
let mut r_36: u8;
v_29 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_31 = a0.f_0.f_6;
t_32 = k_std_map_get_30473c54_u(t_30, t_31, v_29);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_36 = 0u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
let mut v_33: Tstd_Set_a4e5261e;
let mut t_34: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_35: Tstrata_types_RoleId;
v_33 = __f0;
t_34 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_35 = k_strata_kernel_types_owner_role_01c29659(0u8);
r_36 = k_std_set_has_4580e789_u(t_34, v_33, t_35);
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
_ => {
r_37 = 0u8;
}
}
}
x_38 = r_37;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_39: Tstrata_types_PrincipalId;
v_39 = __f0;
r_40 = k_strata_types_PrincipalId_eq_f32e258b_u(v_39, v_27);
}
_ => {
r_40 = 0u8;
}
}
}
x_41 = r_40;
t_42 = ((x_38) | (x_41));
if (t_42) != 0 {
r_43 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2();
} else {
r_43 = __nm_cf288f347f726d25e();
}
r_106 = r_43;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
let mut v_44: Tstrata_types_Record;
let mut t_45: u8;
let mut t_46: u8;
let mut t_47: u8;
let mut r_49: Tstd_Option_01c4cef1;
v_44 = __f0;
t_45 = (&*(x_7))(v_44.f_1.clone());
t_46 = (&*(x_16))(v_44.clone());
t_47 = ((t_45) & (t_46));
if (t_47) != 0 {
let mut t_48: Tstrata_substrate_subscribe_Notice;
t_48 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C0(v_44.f_1, v_44.f_0, v_44.f_2)) };
r_49 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_48)) };
} else {
r_49 = __nm_cf288f347f726d25e();
}
r_106 = r_49;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
let mut v_50: Tstrata_types_Record;
let mut v_51: Tstrata_types_Record;
let mut t_53: u8;
let mut t_54: u8;
let mut r_61: Tstd_Option_01c4cef1;
v_50 = __f0;
v_51 = __f1;
t_53 = (&*(x_7))(v_51.f_1.clone());
t_54 = ((t_53) ^ (1u8));
if (t_54) != 0 {
r_61 = __nm_cf288f347f726d25e();
} else {
let mut t_55: u8;
let mut r_60: Tstd_Option_01c4cef1;
t_55 = (&*(x_16.clone()))(v_51.clone());
if (t_55) != 0 {
let mut t_56: Tstrata_substrate_subscribe_Notice;
t_56 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C0(v_51.f_1, v_51.f_0, v_51.f_2)) };
r_60 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_56)) };
} else {
let mut t_57: u8;
let mut r_59: Tstd_Option_01c4cef1;
t_57 = (&*(x_16))(v_50);
if (t_57) != 0 {
let mut t_58: Tstrata_substrate_subscribe_Notice;
t_58 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C1(v_51.f_1, v_51.f_0)) };
r_59 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_58)) };
} else {
r_59 = __nm_cf288f347f726d25e();
}
r_60 = r_59;
}
r_61 = r_60;
}
r_106 = r_61;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
let mut v_62: Tstrata_types_Record;
let mut t_63: u8;
let mut t_64: u8;
let mut t_65: u8;
let mut r_67: Tstd_Option_01c4cef1;
v_62 = __f0;
t_63 = (&*(x_7))(v_62.f_1.clone());
t_64 = (&*(x_16))(v_62.clone());
t_65 = ((t_63) & (t_64));
if (t_65) != 0 {
let mut t_66: Tstrata_substrate_subscribe_Notice;
t_66 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C1(v_62.f_1, v_62.f_0)) };
r_67 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_66)) };
} else {
r_67 = __nm_cf288f347f726d25e();
}
r_106 = r_67;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
let mut v_71: Tstrata_types_SettingId;
let mut v_72: Tstrata_types_SettingLevel;
let mut v_73: Arc<String>;
let mut r_89: u8;
let mut r_91: Tstd_Option_01c4cef1;
v_71 = __f0;
v_72 = __f1;
v_73 = __f2;
{ let __nm_s = v_72.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C2 => {
let mut r_86: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_74: Tstrata_types_PrincipalId;
let mut t_75: Tstrata_types_Result_a3385c0e;
let mut r_78: Tstd_Option_55a4d743;
let mut r_85: u8;
v_74 = __f0;
t_75 = k_strata_kernel_model_TeamId_new_a5683375(v_73);
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3385c0e::C0(__f0) => {
let mut v_76: Tstrata_types_TeamId;
v_76 = __f0;
r_78 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C1(v_76)) };
}
__nm_Tstrata_types_Result_a3385c0e::C1(__f0) => {
r_78 = __nm_c6b2a31fee67e3456();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_55a4d743::C0 => {
r_85 = 0u8;
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
let mut v_79: Tstrata_types_TeamId;
let mut t_80: Tstrata_types_TenantSchema;
let mut t_81: Tstd_Option_f234e490;
let mut r_84: u8;
v_79 = __f0;
t_80 = a0.f_0.f_5;
t_81 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_80, v_79);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
r_84 = 0u8;
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
let mut v_82: Tstrata_types_TeamDef;
let mut t_83: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
v_82 = __f0;
t_83 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_84 = k_std_set_has_f7dc0dff_u(t_83, v_82.f_2, v_74);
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
_ => {
r_86 = 0u8;
}
}
}
r_89 = r_86;
}
__nm_Tstrata_types_SettingLevel::C3 => {
let mut r_88: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_87: Tstrata_types_PrincipalId;
v_87 = __f0;
r_88 = __nm_seq(&*{v_87.f_0}, &*{v_73});
}
_ => {
r_88 = 0u8;
}
}
}
r_89 = r_88;
}
_ => {
r_89 = 1u8;
}
}
}
if (r_89) != 0 {
let mut t_90: Tstrata_substrate_subscribe_Notice;
t_90 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C4(v_71, v_72)) };
r_91 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_90)) };
} else {
r_91 = __nm_cf288f347f726d25e();
}
r_106 = r_91;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
let mut v_92: Tstrata_types_LedgerAccountId;
let mut v_93: Tstrata_types_LedgerOwner;
let mut v_94: Tstrata_types_LedgerUnit;
let mut v_95: Tstrata_types_LedgerScope;
let mut v_99: u64;
let mut t_101: u8;
let mut r_105: Tstd_Option_01c4cef1;
v_92 = __f0;
v_93 = __f1;
v_94 = __f2;
v_95 = __f3;
v_99 = __f7;
t_101 = k_strata_kernel_ledger_may_hear_33bcf88c_u(a0.f_0, a1, a3.f_3, v_93, v_94.clone(), v_95.f_0.clone());
if (t_101) != 0 {
let mut t_102: u8;
let mut r_103: Tstd_Option_19a690c6;
let mut t_104: Tstrata_substrate_subscribe_Notice;
t_102 = __nm_seq(&*{v_95.f_0.clone()}, &*{""});
if (t_102) != 0 {
r_103 = __nm_c034dd81fc0ce8f0a();
} else {
r_103 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(v_95)) };
}
t_104 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C5(v_92, v_94, r_103, v_99)) };
r_105 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_104)) };
} else {
r_105 = __nm_cf288f347f726d25e();
}
r_106 = r_105;
}
_ => {
r_106 = __nm_cf288f347f726d25e();
}
}
}
r_107 = r_106;
}
r_108 = r_107;
}
return r_108;
}

fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2__nm_init() -> Tstd_Option_01c4cef1 {
let mut t_0: Tstrata_substrate_subscribe_Notice;
t_0 = __nm_ce0ff2fb547953692();
return Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_0)) };
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2() -> Tstd_Option_01c4cef1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2, k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2__nm_init)) }

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_0(mut cp_1: Tstrata_types_Selector, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut r_6: u8;
{ let __nm_s = cp_1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d074abfb::C0 => {
r_6 = 1u8;
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
let mut v_2: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_5: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>;
v_2 = __f0;
t_5 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
r_6 = k_std_array_any_77ece951_u(t_5, v_2);
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_3(mut cp_4: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_4);
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_8(mut cp_9: Tstrata_kernel_rules_Lookup, mut cp_10: Tstrata_types_Principal, mut cp_11: Tstrata_types_Timestamp, mut a0: Tstrata_types_Record) -> u8 {
let mut t_12: Tstrata_types_Result_c4a3b3f7;
let mut r_15: u8;
t_12 = k_strata_kernel_read_visible_in_a16c2a52_u(cp_9, cp_10, a0, cp_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_13: u8;
v_13 = __f0;
r_15 = v_13;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_0(mut cp_68: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>> {
return { let __c0 = cp_68; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_1(mut cp_66: Tstrata_types_State, mut cp_67: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>> {
return { let __c0 = cp_66; let __c1 = a0; let __c2 = cp_67; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_16(mut cp_17: Tstrata_types_SegmentId, mut a0: Tstrata_types_SegmentId) -> u8 {
return k_strata_types_SegmentId_eq_70eafeff_u(a0, cp_17);
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_2(mut cp_63: Tstrata_types_State, mut cp_64: Tstrata_types_Selector, mut cp_65: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_63; let __c1 = a0; let __c2 = cp_64; let __c3 = cp_65; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_25(mut cp_26: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_26);
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_3(mut cp_59: Tstrata_types_State, mut cp_60: Tstrata_kernel_segments_Segment, mut cp_61: Tstrata_types_Selector, mut cp_62: Tstrata_types_Principal, mut a0: u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_59; let __c1 = cp_60; let __c2 = cp_61; let __c3 = cp_62; let __c4 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_segment_notic_80936d0c_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_4(mut cp_5: Tstrata_types_State, mut cp_7: Tstrata_kernel_segments_Segment, mut cp_14: Tstrata_types_Selector, mut cp_29: Tstrata_types_Principal, mut cp_45: u64, mut a0: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1 {
let mut r_58: Tstd_Option_01c4cef1;
{ let __nm_s = cp_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_58 = __nm_cf288f347f726d25e();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_6: Tstrata_types_TenantState;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: Tstrata_types_SegmentId;
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: u8;
let mut r_57: Tstd_Option_01c4cef1;
v_6 = __f0;
t_8 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0, v_6.f_0.clone());
t_9 = ((t_8) ^ (1u8));
t_10 = a0.f_4.f_0.clone();
t_11 = k_strata_types_SegmentId_eq_70eafeff_u(cp_7.f_0.clone(), t_10);
t_12 = ((t_11) ^ (1u8));
t_13 = ((t_9) | (t_12));
if (t_13) != 0 {
r_57 = __nm_cf288f347f726d25e();
} else {
let mut r_19: u8;
let mut r_56: Tstd_Option_01c4cef1;
{ let __nm_s = cp_14.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_349df6dc::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_349df6dc::C1(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_18: Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>;
v_15 = __f0;
t_18 = { let __c0 = a0.f_4.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_SegmentId| -> u8 { k_strata_substrate_subscribe_segment_notic_80936d0c_l_16(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>) };
r_19 = k_std_array_any_d75e727c_u(t_18, v_15);
}
_ => {
__nm_trap();
}
}
}
if (r_19) != 0 {
let mut r_23: u8;
let mut r_55: Tstd_Option_01c4cef1;
{ let __nm_s = cp_14.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c8025b52::C0 => {
let mut r_21: u8;
{ let __nm_s = cp_14.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_21 = 1u8;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
r_21 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstd_Option_c8025b52::C1(__f0) => {
r_23 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
let mut r_28: u8;
let mut r_54: Tstd_Option_01c4cef1;
{ let __nm_s = cp_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d074abfb::C0 => {
r_28 = 1u8;
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
let mut v_24: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_27: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>;
v_24 = __f0;
t_27 = { let __c0 = cp_7.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_subscribe_segment_notic_80936d0c_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
r_28 = k_std_array_any_77ece951_u(t_27, v_24);
}
_ => {
__nm_trap();
}
}
}
if (r_28) != 0 {
let mut t_30: Tstrata_types_Result_c7820ccb;
let mut r_33: u8;
let mut r_53: Tstd_Option_01c4cef1;
t_30 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_6.clone(), cp_29.clone(), cp_7.clone());
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
r_33 = 1u8;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
r_33 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_33) != 0 {
let mut t_34: Tstrata_kernel_rules_Lookup;
let mut t_35: Tstrata_types_PrincipalId;
let mut t_36: Tstrata_types_Result_0fb4ac60;
let mut r_52: Tstd_Option_01c4cef1;
t_34 = Tstrata_kernel_rules_Lookup { f_0: v_6.clone(), f_1: cp_5.f_2.clone() };
t_35 = a0.f_4.f_1.clone();
t_36 = k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(t_34, cp_7.clone(), t_35);
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_37: Tstd_Option_f8e46209;
let mut r_50: Tstd_Option_01c4cef1;
v_37 = __f0;
{ let __nm_s = v_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_50 = __nm_cf288f347f726d25e();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_38: Tstrata_types_Record;
let mut t_39: Tstrata_kernel_rules_Lookup;
let mut t_40: Tstrata_types_Result_c4a3b3f7;
let mut r_49: Tstd_Option_01c4cef1;
v_38 = __f0;
t_39 = Tstrata_kernel_rules_Lookup { f_0: v_6, f_1: cp_5.f_2 };
t_40 = k_strata_kernel_segments_member_visible_1e130fae_u(t_39, cp_29, cp_7, v_38, a0.f_1);
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_41: u8;
let mut r_47: Tstd_Option_01c4cef1;
v_41 = __f0;
if (v_41) != 0 {
let mut t_42: Tstrata_types_SegmentId;
let mut t_43: Tstrata_types_PrincipalId;
let mut t_44: Tstrata_types_SegmentDirection;
let mut t_46: Tstrata_substrate_subscribe_Notice;
t_42 = a0.f_4.f_0.clone();
t_43 = a0.f_4.f_1.clone();
t_44 = a0.f_4.f_2;
t_46 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C6(t_42, t_43, t_44, cp_45)) };
r_47 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_46)) };
} else {
r_47 = __nm_cf288f347f726d25e();
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
r_49 = __nm_cf288f347f726d25e();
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
r_52 = r_50;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
r_52 = __nm_cf288f347f726d25e();
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = __nm_cf288f347f726d25e();
}
r_54 = r_53;
} else {
r_54 = __nm_cf288f347f726d25e();
}
r_55 = r_54;
} else {
r_55 = __nm_cf288f347f726d25e();
}
r_56 = r_55;
} else {
r_56 = __nm_cf288f347f726d25e();
}
r_57 = r_56;
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
return r_58;
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_kernel_segments_Segment, mut a4: u64, mut a5: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1 {
let mut r_48: Tstd_Option_01c4cef1;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_48 = __nm_cf288f347f726d25e();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_0: Tstrata_types_TenantState;
let mut t_1: u8;
let mut t_2: u8;
let mut t_3: Tstrata_types_SegmentId;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_47: Tstd_Option_01c4cef1;
v_0 = __f0;
t_1 = k_strata_types_TenantId_eq_dc38ce95_u(a5.f_0, v_0.f_0.clone());
t_2 = ((t_1) ^ (1u8));
t_3 = a5.f_4.f_0.clone();
t_4 = k_strata_types_SegmentId_eq_70eafeff_u(a3.f_0.clone(), t_3);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_2) | (t_5));
if (t_6) != 0 {
r_47 = __nm_cf288f347f726d25e();
} else {
let mut r_11: u8;
let mut r_46: Tstd_Option_01c4cef1;
{ let __nm_s = a2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_349df6dc::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_349df6dc::C1(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>;
v_7 = __f0;
t_10 = { let __c0 = a5.f_4.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_SegmentId| -> u8 { k_strata_substrate_subscribe_segment_notic_80936d0c_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>) };
r_11 = k_std_array_any_d75e727c_u(t_10, v_7);
}
_ => {
__nm_trap();
}
}
}
if (r_11) != 0 {
let mut r_15: u8;
let mut r_45: Tstd_Option_01c4cef1;
{ let __nm_s = a2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c8025b52::C0 => {
let mut r_13: u8;
{ let __nm_s = a2.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_13 = 1u8;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_13;
}
__nm_Tstd_Option_c8025b52::C1(__f0) => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
let mut r_20: u8;
let mut r_44: Tstd_Option_01c4cef1;
{ let __nm_s = a2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d074abfb::C0 => {
r_20 = 1u8;
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
let mut v_16: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>;
v_16 = __f0;
t_19 = { let __c0 = a3.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_subscribe_segment_notic_80936d0c_u_l_17(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
r_20 = k_std_array_any_77ece951_u(t_19, v_16);
}
_ => {
__nm_trap();
}
}
}
if (r_20) != 0 {
let mut t_21: Tstrata_types_Result_c7820ccb;
let mut r_24: u8;
let mut r_43: Tstd_Option_01c4cef1;
t_21 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_0.clone(), a1.clone(), a3.clone());
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
r_24 = 1u8;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
r_24 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_24) != 0 {
let mut t_25: Tstrata_kernel_rules_Lookup;
let mut t_26: Tstrata_types_PrincipalId;
let mut t_27: Tstrata_types_Result_0fb4ac60;
let mut r_42: Tstd_Option_01c4cef1;
t_25 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
t_26 = a5.f_4.f_1.clone();
t_27 = k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(t_25, a3.clone(), t_26);
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_28: Tstd_Option_f8e46209;
let mut r_40: Tstd_Option_01c4cef1;
v_28 = __f0;
{ let __nm_s = v_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_40 = __nm_cf288f347f726d25e();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_29: Tstrata_types_Record;
let mut t_30: Tstrata_kernel_rules_Lookup;
let mut t_31: Tstrata_types_Result_c4a3b3f7;
let mut r_39: Tstd_Option_01c4cef1;
v_29 = __f0;
t_30 = Tstrata_kernel_rules_Lookup { f_0: v_0, f_1: a0.f_2 };
t_31 = k_strata_kernel_segments_member_visible_1e130fae_u(t_30, a1, a3, v_29, a5.f_1);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_32: u8;
let mut r_37: Tstd_Option_01c4cef1;
v_32 = __f0;
if (v_32) != 0 {
let mut t_33: Tstrata_types_SegmentId;
let mut t_34: Tstrata_types_PrincipalId;
let mut t_35: Tstrata_types_SegmentDirection;
let mut t_36: Tstrata_substrate_subscribe_Notice;
t_33 = a5.f_4.f_0.clone();
t_34 = a5.f_4.f_1.clone();
t_35 = a5.f_4.f_2;
t_36 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C6(t_33, t_34, t_35, a4)) };
r_37 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_36)) };
} else {
r_37 = __nm_cf288f347f726d25e();
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
r_39 = __nm_cf288f347f726d25e();
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_40;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
r_42 = __nm_cf288f347f726d25e();
}
_ => {
__nm_trap();
}
}
}
r_43 = r_42;
} else {
r_43 = __nm_cf288f347f726d25e();
}
r_44 = r_43;
} else {
r_44 = __nm_cf288f347f726d25e();
}
r_45 = r_44;
} else {
r_45 = __nm_cf288f347f726d25e();
}
r_46 = r_45;
} else {
r_46 = __nm_cf288f347f726d25e();
}
r_47 = r_46;
}
r_48 = r_47;
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_u_l_17(mut cp_18: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_18);
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_u_l_8(mut cp_9: Tstrata_types_SegmentId, mut a0: Tstrata_types_SegmentId) -> u8 {
return k_strata_types_SegmentId_eq_70eafeff_u(a0, cp_9);
}

struct __nm_Ks {
__nm_c034dd81fc0ce8f0a: std::cell::RefCell<Option<Tstd_Option_19a690c6>>,
__nm_c0e62be7bc3d08fc1: std::cell::RefCell<Option<Tstd_Option_c8025b52>>,
__nm_c47a052872b15098c: std::cell::RefCell<Option<Tstd_Option_349df6dc>>,
__nm_c6b2a31fee67e3456: std::cell::RefCell<Option<Tstd_Option_55a4d743>>,
__nm_c710eda39e9737470: std::cell::RefCell<Option<Tstd_Option_d074abfb>>,
__nm_c99d0c1fe876cd729: std::cell::RefCell<Option<Tstd_Option_fc93d43d>>,
__nm_ca60895f54be2a7dd: std::cell::RefCell<Option<Tstd_Option_e11fcfff>>,
__nm_cd8553772cad69445: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_ce0ff2fb547953692: std::cell::RefCell<Option<Tstrata_substrate_subscribe_Notice>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_ceea6a5980335ab30: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cf288f347f726d25e: std::cell::RefCell<Option<Tstd_Option_01c4cef1>>,
__nm_t09b3936de12d307c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0e2370fbe60bb7ca: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2f0c6ab781347b76: std::cell::RefCell<Option<Arc<String>>>,
__nm_t340d8d1f9b483108: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t38bd3b52cd4a0dfa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t44350ce2d7a707f9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4839a9292f6bad97: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5632ba301e238e87: std::cell::RefCell<Option<Arc<String>>>,
__nm_t577917295f94ade8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t890c384fa424a1a5: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta3432418326b9f53: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta5ad84e101e4adfa: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb88911514acc6a09: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc1bcb656de6a1166: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf14f2c6d8553700d: std::cell::RefCell<Option<Arc<String>>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094: std::cell::RefCell<Option<Tstrata_types_Result_35d47933>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7: std::cell::RefCell<Option<Tstrata_types_Result_e190b6db>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb: std::cell::RefCell<Option<Tstrata_types_Result_ec18d034>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31: std::cell::RefCell<Option<Tstrata_types_Result_c0ed982e>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4: std::cell::RefCell<Option<Tstrata_types_Result_1842ade8>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13: std::cell::RefCell<Option<Tstrata_types_Result_b7cb754b>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540: std::cell::RefCell<Option<Tstrata_types_Result_31c6ac90>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc: std::cell::RefCell<Option<Tstrata_types_Result_35f0b83f>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d: std::cell::RefCell<Option<Tstrata_types_Result_31c6ac90>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0: std::cell::RefCell<Option<Tstrata_types_Result_78445723>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e: std::cell::RefCell<Option<Tstrata_types_Result_35f0b83f>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae: std::cell::RefCell<Option<Tstrata_types_Result_eb948ebf>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e: std::cell::RefCell<Option<Tstrata_types_Result_31c6ac90>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79: std::cell::RefCell<Option<Tstrata_types_Result_1842ade8>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46: std::cell::RefCell<Option<Tstrata_types_Result_e190b6db>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5: std::cell::RefCell<Option<Tstrata_types_Result_ec18d034>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421: std::cell::RefCell<Option<Tstrata_types_Result_b7cb754b>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33: std::cell::RefCell<Option<Tstrata_types_Result_c0ed982e>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4: std::cell::RefCell<Option<Tstrata_types_Result_35f0b83f>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6: std::cell::RefCell<Option<Tstrata_types_Result_eb948ebf>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f: std::cell::RefCell<Option<Tstrata_types_Result_78445723>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae: std::cell::RefCell<Option<Tstrata_types_Result_31c6ac90>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a: std::cell::RefCell<Option<Tstrata_types_Result_35d47933>>,
k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0: std::cell::RefCell<Option<Tstrata_types_Result_35f0b83f>>,
k_strata_substrate_subscribe_admit_51644478_kc095a93d: std::cell::RefCell<Option<Tstrata_types_Result_bf6b37d9>>,
k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67: std::cell::RefCell<Option<Tstrata_types_Result_bf6b37d9>>,
k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238: std::cell::RefCell<Option<Tstrata_types_Result_bf6b37d9>>,
k_strata_substrate_subscribe_emitted_kinds_35f865e0_kc2f9104a: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_substrate_subscribe_kebab_88d355f9_k228ef986: std::cell::RefCell<Option<Tstd_Tuple2_4b9ecb9a>>,
k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb: std::cell::RefCell<Option<Tstrata_types_Coverage>>,
k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478: std::cell::RefCell<Option<Tstrata_types_Coverage>>,
k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2: std::cell::RefCell<Option<Tstd_Option_01c4cef1>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c034dd81fc0ce8f0a: std::cell::RefCell::new(None), __nm_c0e62be7bc3d08fc1: std::cell::RefCell::new(None), __nm_c47a052872b15098c: std::cell::RefCell::new(None), __nm_c6b2a31fee67e3456: std::cell::RefCell::new(None), __nm_c710eda39e9737470: std::cell::RefCell::new(None), __nm_c99d0c1fe876cd729: std::cell::RefCell::new(None), __nm_ca60895f54be2a7dd: std::cell::RefCell::new(None), __nm_cd8553772cad69445: std::cell::RefCell::new(None), __nm_ce0ff2fb547953692: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_ceea6a5980335ab30: std::cell::RefCell::new(None), __nm_cf288f347f726d25e: std::cell::RefCell::new(None), __nm_t09b3936de12d307c: std::cell::RefCell::new(None), __nm_t0e2370fbe60bb7ca: std::cell::RefCell::new(None), __nm_t2f0c6ab781347b76: std::cell::RefCell::new(None), __nm_t340d8d1f9b483108: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t38bd3b52cd4a0dfa: std::cell::RefCell::new(None), __nm_t44350ce2d7a707f9: std::cell::RefCell::new(None), __nm_t4839a9292f6bad97: std::cell::RefCell::new(None), __nm_t5632ba301e238e87: std::cell::RefCell::new(None), __nm_t577917295f94ade8: std::cell::RefCell::new(None), __nm_t890c384fa424a1a5: std::cell::RefCell::new(None), __nm_ta3432418326b9f53: std::cell::RefCell::new(None), __nm_ta5ad84e101e4adfa: std::cell::RefCell::new(None), __nm_tb88911514acc6a09: std::cell::RefCell::new(None), __nm_tc1bcb656de6a1166: std::cell::RefCell::new(None), __nm_tf14f2c6d8553700d: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a: std::cell::RefCell::new(None), k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0: std::cell::RefCell::new(None), k_strata_substrate_subscribe_admit_51644478_kc095a93d: std::cell::RefCell::new(None), k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67: std::cell::RefCell::new(None), k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238: std::cell::RefCell::new(None), k_strata_substrate_subscribe_emitted_kinds_35f865e0_kc2f9104a: std::cell::RefCell::new(None), k_strata_substrate_subscribe_kebab_88d355f9_k228ef986: std::cell::RefCell::new(None), k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82: std::cell::RefCell::new(None), k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb: std::cell::RefCell::new(None), k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478: std::cell::RefCell::new(None), k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c034dd81fc0ce8f0a() -> Tstd_Option_19a690c6 { __NM_KS.with(|k| __nm_kget(&k.__nm_c034dd81fc0ce8f0a, || Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) })) }
#[inline]
fn __nm_c0e62be7bc3d08fc1() -> Tstd_Option_c8025b52 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0e62be7bc3d08fc1, || Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C0) })) }
#[inline]
fn __nm_c47a052872b15098c() -> Tstd_Option_349df6dc { __NM_KS.with(|k| __nm_kget(&k.__nm_c47a052872b15098c, || Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C0) })) }
#[inline]
fn __nm_c6b2a31fee67e3456() -> Tstd_Option_55a4d743 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6b2a31fee67e3456, || Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) })) }
#[inline]
fn __nm_c710eda39e9737470() -> Tstd_Option_d074abfb { __NM_KS.with(|k| __nm_kget(&k.__nm_c710eda39e9737470, || Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C0) })) }
#[inline]
fn __nm_c99d0c1fe876cd729() -> Tstd_Option_fc93d43d { __NM_KS.with(|k| __nm_kget(&k.__nm_c99d0c1fe876cd729, || Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) })) }
#[inline]
fn __nm_ca60895f54be2a7dd() -> Tstd_Option_e11fcfff { __NM_KS.with(|k| __nm_kget(&k.__nm_ca60895f54be2a7dd, || Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C0) })) }
#[inline]
fn __nm_cd8553772cad69445() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd8553772cad69445, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) })) }
#[inline]
fn __nm_ce0ff2fb547953692() -> Tstrata_substrate_subscribe_Notice { __NM_KS.with(|k| __nm_kget(&k.__nm_ce0ff2fb547953692, || Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C3) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_ceea6a5980335ab30() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ceea6a5980335ab30, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C30) })) }
#[inline]
fn __nm_cf288f347f726d25e() -> Tstd_Option_01c4cef1 { __NM_KS.with(|k| __nm_kget(&k.__nm_cf288f347f726d25e, || Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) })) }
#[inline]
fn __nm_t09b3936de12d307c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t09b3936de12d307c, || Arc::new(String::from("RecordDeleted")))) }
#[inline]
fn __nm_t0e2370fbe60bb7ca() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0e2370fbe60bb7ca, || Arc::new(String::from("segments names no segment")))) }
#[inline]
fn __nm_t2f0c6ab781347b76() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2f0c6ab781347b76, || Arc::new(String::from("LedgerEntryPosted")))) }
#[inline]
fn __nm_t340d8d1f9b483108() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t340d8d1f9b483108, || Arc::new(String::from("app.")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t38bd3b52cd4a0dfa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t38bd3b52cd4a0dfa, || Arc::new(String::from("the event kind ")))) }
#[inline]
fn __nm_t44350ce2d7a707f9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t44350ce2d7a707f9, || Arc::new(String::from("RecordCreated")))) }
#[inline]
fn __nm_t4839a9292f6bad97() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4839a9292f6bad97, || Arc::new(String::from("AutomationSuspended")))) }
#[inline]
fn __nm_t5632ba301e238e87() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5632ba301e238e87, || Arc::new(String::from("SettingChanged")))) }
#[inline]
fn __nm_t577917295f94ade8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t577917295f94ade8, || Arc::new(String::from("RecordUpdated")))) }
#[inline]
fn __nm_t890c384fa424a1a5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t890c384fa424a1a5, || Arc::new(String::from("SchemaChanged")))) }
#[inline]
fn __nm_ta3432418326b9f53() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta3432418326b9f53, || Arc::new(String::from("MemberChanged")))) }
#[inline]
fn __nm_ta5ad84e101e4adfa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta5ad84e101e4adfa, || Arc::new(String::from("TenantCreated")))) }
#[inline]
fn __nm_tb88911514acc6a09() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb88911514acc6a09, || Arc::new(String::from("a transition name is one to 96 characters")))) }
#[inline]
fn __nm_tc1bcb656de6a1166() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc1bcb656de6a1166, || Arc::new(String::from("units names no unit, so it would match nothing")))) }
#[inline]
fn __nm_tf14f2c6d8553700d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf14f2c6d8553700d, || Arc::new(String::from("the events of ")))) }

