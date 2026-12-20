#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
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
pub fn __nm_zero() -> Self { Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) } }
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
let mut v_0: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_4: Arc<dyn Fn(Tstrata_types_EventKind) -> u8> = (Arc::new(|_p0: Tstrata_types_EventKind| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EventKind) -> u8>);
let mut r_5: u8 = 0u8;
let mut x_6: u8 = 0u8;
let mut v_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_14: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_15: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_16: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_17: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_18: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_26: u8 = 0u8;
let mut v_27: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_28: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_30: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_31: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_32: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_35: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_36: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_37: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_38: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_39: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_40: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_41: u64 = 0u64;
let mut v_42: Arc<String> = Arc::new(String::new());
let mut r_43: u8 = 0u8;
let mut r_44: u8 = 0u8;
let mut x_45: u8 = 0u8;
let mut v_46: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut v_47: Arc<String> = Arc::new(String::new());
let mut v_48: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_50: u64 = 0u64;
let mut v_51: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_52: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_53: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_54: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_55: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_56: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_57: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_58: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_59: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_60: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_61: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_62: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_63: Arc<String> = Arc::new(String::new());
let mut v_64: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_65: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_66: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_67: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_68: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_69: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_70: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_71: u64 = 0u64;
let mut v_72: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8>);
let mut r_76: u8 = 0u8;
let mut r_77: u8 = 0u8;
let mut x_78: u8 = 0u8;
let mut r_79: u8 = 0u8;
let mut r_80: u8 = 0u8;
let mut r_81: u8 = 0u8;
let mut v_82: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut r_83: u8 = 0u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_349df6dc::C0 => {
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c8025b52::C0 => {
r_5 = 1u8;
}
__nm_Tstd_Option_c8025b52::C1(__f0) => {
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
v_7 = __f0;
{ let __nm_s = a1.f_6.clone();
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_8 = __f0.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_14 = __f0.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
{ let __nm_s = v_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ccceeea5::C0 => {
r_26 = 0u8;
}
__nm_Tstd_Option_ccceeea5::C1(__f0) => {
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
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_27 = __f0.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
v_30 = __f2.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
v_37 = __f3.clone();
v_38 = __f4.clone();
v_39 = __f5.clone();
v_40 = __f6.clone();
v_41 = __f7.clone();
v_42 = __f8.clone();
r_43 = 0u8;
}
_ => {
__nm_trap();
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
v_46 = __f0;
{ let __nm_s = a1.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_47 = __f0;
r_76 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_48 = __f0;
v_49 = __f1;
v_50 = __f2;
r_76 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_76 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_53 = __f0;
r_76 = 0u8;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_54 = __f0;
v_55 = __f1;
v_56 = __f2;
r_76 = 0u8;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_57 = __f0;
r_76 = 0u8;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_58 = __f0;
v_59 = __f1;
v_60 = __f2;
r_76 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_61 = __f0;
v_62 = __f1;
v_63 = __f2;
r_76 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_64 = __f0;
v_65 = __f1;
v_66 = __f2;
v_67 = __f3;
v_68 = __f4;
v_69 = __f5;
v_70 = __f6;
v_71 = __f7;
v_72 = __f8;
t_75 = { let __c0 = v_66; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> u8 { k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_73(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8>) };
r_76 = k_std_array_any_21c63fe1_u(t_75, v_46);
}
_ => {
__nm_trap();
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
if (x_45) != 0 {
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
v_82 = __f0;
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
let mut t_3: Arc<String> = Arc::new(String::new());
t_3 = k_strata_substrate_subscribe_kind_of_e1c74888(cp_2);
return __nm_seq(&*{a0.f_0}, &*{t_3});
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_19(mut cp_23: Arc<Vec<Arc<String>>>, mut a0: Arc<String>) -> u8 {
let mut t_22: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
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
return k_strata_substrate_subscribe_Selector_all_ec27eda1_k686d0b6d();
}

fn k_strata_substrate_subscribe_Selector_all_ec27eda1_k686d0b6d__nm_init() -> Tstrata_types_Selector {
let mut t_0: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut t_1: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut t_2: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut t_3: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut t_4: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
t_0 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C0) };
t_1 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C0) };
t_2 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C0) };
t_3 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C0) };
t_4 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
return Tstrata_types_Selector { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
}

pub fn k_strata_substrate_subscribe_Selector_all_ec27eda1_k686d0b6d() -> Tstrata_types_Selector { __nm_konst(10230863116411820008u64, "k_strata_substrate_subscribe_Selector_all_ec27eda1_k686d0b6d", k_strata_substrate_subscribe_Selector_all_ec27eda1_k686d0b6d__nm_init) }

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae(mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>>) };
}

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c() -> Tstd_Option_ac72a09a { __nm_konst(12948254730685083803u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c", k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k13f4840a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a segment id"));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k13f4840a() -> Arc<String> { __nm_konst(1739595249410970890u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k13f4840a", k_strata_substrate_subscribe_Selector_from_db4326ae_k13f4840a__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k23099283__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k23099283() -> Arc<String> { __nm_konst(10823511623726517117u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k23099283", k_strata_substrate_subscribe_Selector_from_db4326ae_k23099283__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094__nm_init() -> Tstrata_types_Result_35d47933 {
let mut t_0: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_EventKind>::new());
return Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094() -> Tstrata_types_Result_35d47933 { __nm_konst(8032527345773701570u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094", k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7__nm_init() -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7() -> Tstrata_types_Result_e190b6db { __nm_konst(7916667899025463261u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7", k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb__nm_init() -> Tstrata_types_Result_ec18d034 {
let mut t_0: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
t_0 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
return Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb() -> Tstrata_types_Result_ec18d034 { __nm_konst(16740715095232061424u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb", k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31__nm_init() -> Tstrata_types_Result_c0ed982e {
let mut t_0: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
t_0 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C0) };
return Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31() -> Tstrata_types_Result_c0ed982e { __nm_konst(4947254955747371645u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31", k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4__nm_init() -> Tstrata_types_Result_1842ade8 {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
return Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4() -> Tstrata_types_Result_1842ade8 { __nm_konst(15122440621456104471u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4", k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13__nm_init() -> Tstrata_types_Result_b7cb754b {
let mut t_0: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
t_0 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C0) };
return Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13() -> Tstrata_types_Result_b7cb754b { __nm_konst(10061349396654692645u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13", k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540__nm_init() -> Tstrata_types_Result_31c6ac90 {
return Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(Arc::new(String::from("segments names no segment")))) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540() -> Tstrata_types_Result_31c6ac90 { __nm_konst(16887668002307064594u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540", k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286() -> Arc<String> { __nm_konst(5880116970762962123u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286", k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc__nm_init() -> Tstrata_types_Result_35f0b83f {
let mut t_0: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
t_0 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C0) };
return Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc() -> Tstrata_types_Result_35f0b83f { __nm_konst(17755730406043197121u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc", k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k9af2bcfc__nm_init() -> Arc<String> {
return Arc::new(String::from("the event kind "));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k9af2bcfc() -> Arc<String> { __nm_konst(5305703502333325393u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k9af2bcfc", k_strata_substrate_subscribe_Selector_from_db4326ae_k9af2bcfc__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d__nm_init() -> Tstrata_types_Result_31c6ac90 {
let mut t_0: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
t_0 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C0) };
return Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d() -> Tstrata_types_Result_31c6ac90 { __nm_konst(8425752169121285165u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d", k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_ka11e0322__nm_init() -> Arc<String> {
return Arc::new(String::from("app."));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_ka11e0322() -> Arc<String> { __nm_konst(7184164892732226001u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_ka11e0322", k_strata_substrate_subscribe_Selector_from_db4326ae_ka11e0322__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kaf8c672a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not emitted; the kinds are "));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kaf8c672a() -> Arc<String> { __nm_konst(11241183946200743470u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_kaf8c672a", k_strata_substrate_subscribe_Selector_from_db4326ae_kaf8c672a__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0__nm_init() -> Tstrata_types_Result_78445723 {
let mut t_0: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
return Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0() -> Tstrata_types_Result_78445723 { __nm_konst(8348748358709326409u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0", k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e__nm_init() -> Tstrata_types_Result_35f0b83f {
return Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(Arc::new(String::from("units names no unit, so it would match nothing")))) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e() -> Tstrata_types_Result_35f0b83f { __nm_konst(15830626810370450634u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e", k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kbdef596e__nm_init() -> Arc<String> {
return Arc::new(String::from(" is declared by the tenant, and the kernel has no declare-event-kind or emit-event, so no tenant kind is emitted"));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kbdef596e() -> Arc<String> { __nm_konst(10041443518876036689u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_kbdef596e", k_strata_substrate_subscribe_Selector_from_db4326ae_kbdef596e__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kc34165d0__nm_init() -> Arc<String> {
return Arc::new(String::from("urn:uuid:"));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kc34165d0() -> Arc<String> { __nm_konst(17007769751562218381u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_kc34165d0", k_strata_substrate_subscribe_Selector_from_db4326ae_kc34165d0__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae__nm_init() -> Tstrata_types_Result_eb948ebf {
let mut t_0: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_LedgerUnit>::new());
return Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae() -> Tstrata_types_Result_eb948ebf { __nm_konst(12385840615616320824u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae", k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kdf313dee__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kdf313dee() -> Arc<String> { __nm_konst(16329270829363615909u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_kdf313dee", k_strata_substrate_subscribe_Selector_from_db4326ae_kdf313dee__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_ke2dc43ab__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an event kind: "));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_ke2dc43ab() -> Arc<String> { __nm_konst(4764207441667239219u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_ke2dc43ab", k_strata_substrate_subscribe_Selector_from_db4326ae_ke2dc43ab__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("a transition name is one to 96 characters")))) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16() -> Tstrata_types_Result_bf59562b { __nm_konst(1914078517007104085u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16", k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16__nm_init) }

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_0(mut cp_1478: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>> {
return { let __c0 = cp_1478; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_1(mut cp_1476: Tstd_Option_fc93d43d, mut cp_1477: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>> {
return { let __c0 = a0; let __c1 = cp_1476; let __c2 = cp_1477; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_119(mut a0: u8) -> u8 {
let mut t_120: Big = Big::default();
let mut t_121: Big = Big::default();
let mut t_122: u8 = 0u8;
let mut t_123: Big = Big::default();
let mut t_124: Big = Big::default();
let mut t_125: u8 = 0u8;
let mut t_126: u8 = 0u8;
let mut t_127: Big = Big::default();
let mut t_128: Big = Big::default();
let mut t_129: u8 = 0u8;
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
let mut t_135: Big = Big::default();
let mut t_136: Big = Big::default();
let mut t_137: u8 = 0u8;
let mut t_138: Big = Big::default();
let mut t_139: Big = Big::default();
let mut t_140: u8 = 0u8;
let mut t_141: u8 = 0u8;
t_120 = Big::S(48i64);
t_121 = __nm_bofu(((a0) as u128));
t_122 = __nm_ble(t_120, t_121);
t_123 = __nm_bofu(((a0) as u128));
t_124 = Big::S(57i64);
t_125 = __nm_ble(t_123, t_124);
t_126 = ((t_122) & (t_125));
t_127 = Big::S(65i64);
t_128 = __nm_bofu(((a0) as u128));
t_129 = __nm_ble(t_127, t_128);
t_130 = __nm_bofu(((a0) as u128));
t_131 = Big::S(70i64);
t_132 = __nm_ble(t_130, t_131);
t_133 = ((t_129) & (t_132));
t_134 = ((t_126) | (t_133));
t_135 = Big::S(97i64);
t_136 = __nm_bofu(((a0) as u128));
t_137 = __nm_ble(t_135, t_136);
t_138 = __nm_bofu(((a0) as u128));
t_139 = Big::S(102i64);
t_140 = __nm_ble(t_138, t_139);
t_141 = ((t_137) & (t_140));
return ((t_134) | (t_141));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_1382(mut cp_1383: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_1383});
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_2(mut cp_1473: Tstd_Option_fc93d43d, mut cp_1474: Tstd_Option_fc93d43d, mut cp_1475: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395> {
return { let __c0 = cp_1473; let __c1 = a0; let __c2 = cp_1474; let __c3 = cp_1475; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Tstrata_types_Result_d86f8395 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_20(mut a0: u8) -> u8 {
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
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

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3(mut cp_4: Tstd_Option_fc93d43d, mut cp_1302: Tstd_Option_fc93d43d, mut cp_1335: Tstd_Option_fc93d43d, mut cp_1364: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395 {
let mut v_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut t_10: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut v_15: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_43: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_44: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_45: u8 = 0u8;
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: u64 = 0u64;
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: u64 = 0u64;
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u64 = 0u64;
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: u64 = 0u64;
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u64 = 0u64;
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut r_88: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: u8 = 0u8;
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: u8 = 0u8;
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: u8 = 0u8;
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: u8 = 0u8;
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut t_103: u8 = 0u8;
let mut t_104: u8 = 0u8;
let mut t_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut t_107: u8 = 0u8;
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut t_110: u8 = 0u8;
let mut t_111: u8 = 0u8;
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: u8 = 0u8;
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: u8 = 0u8;
let mut t_118: u8 = 0u8;
let mut t_142: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_143: Big = Big::default();
let mut t_144: Big = Big::default();
let mut t_145: Big = Big::default();
let mut t_146: u64 = 0u64;
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Big = Big::default();
let mut t_149: Big = Big::default();
let mut t_150: Big = Big::default();
let mut t_151: u64 = 0u64;
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Big = Big::default();
let mut t_155: Big = Big::default();
let mut t_156: Big = Big::default();
let mut t_157: u64 = 0u64;
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Big = Big::default();
let mut t_161: Big = Big::default();
let mut t_162: Big = Big::default();
let mut t_163: u64 = 0u64;
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Big = Big::default();
let mut t_167: Big = Big::default();
let mut t_168: Big = Big::default();
let mut t_169: u64 = 0u64;
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_173: u8 = 0u8;
let mut t_174: Big = Big::default();
let mut t_175: Big = Big::default();
let mut t_176: Big = Big::default();
let mut t_177: u64 = 0u64;
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Big = Big::default();
let mut t_180: Big = Big::default();
let mut t_181: Big = Big::default();
let mut t_182: u64 = 0u64;
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Big = Big::default();
let mut t_186: Big = Big::default();
let mut t_187: Big = Big::default();
let mut t_188: u64 = 0u64;
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Big = Big::default();
let mut t_192: Big = Big::default();
let mut t_193: Big = Big::default();
let mut t_194: u64 = 0u64;
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: Big = Big::default();
let mut t_200: u64 = 0u64;
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Big = Big::default();
let mut t_205: Big = Big::default();
let mut t_206: Big = Big::default();
let mut t_207: u64 = 0u64;
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Big = Big::default();
let mut t_212: Big = Big::default();
let mut t_213: Big = Big::default();
let mut t_214: u64 = 0u64;
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Big = Big::default();
let mut t_217: Big = Big::default();
let mut t_218: Big = Big::default();
let mut t_219: u64 = 0u64;
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Big = Big::default();
let mut t_223: Big = Big::default();
let mut t_224: Big = Big::default();
let mut t_225: u64 = 0u64;
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Big = Big::default();
let mut t_229: Big = Big::default();
let mut t_230: Big = Big::default();
let mut t_231: u64 = 0u64;
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Big = Big::default();
let mut t_235: Big = Big::default();
let mut t_236: Big = Big::default();
let mut t_237: u64 = 0u64;
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Big = Big::default();
let mut t_242: Big = Big::default();
let mut t_243: Big = Big::default();
let mut t_244: u64 = 0u64;
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Big = Big::default();
let mut t_250: Big = Big::default();
let mut t_251: Big = Big::default();
let mut t_252: u64 = 0u64;
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Big = Big::default();
let mut t_255: Big = Big::default();
let mut t_256: Big = Big::default();
let mut t_257: u64 = 0u64;
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Big = Big::default();
let mut t_261: Big = Big::default();
let mut t_262: Big = Big::default();
let mut t_263: u64 = 0u64;
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Big = Big::default();
let mut t_267: Big = Big::default();
let mut t_268: Big = Big::default();
let mut t_269: u64 = 0u64;
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Big = Big::default();
let mut t_273: Big = Big::default();
let mut t_274: Big = Big::default();
let mut t_275: u64 = 0u64;
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Big = Big::default();
let mut t_280: Big = Big::default();
let mut t_281: Big = Big::default();
let mut t_282: u64 = 0u64;
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: Arc<String> = Arc::new(String::new());
let mut t_285: Arc<String> = Arc::new(String::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Big = Big::default();
let mut t_288: Big = Big::default();
let mut t_289: Big = Big::default();
let mut t_290: u64 = 0u64;
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Big = Big::default();
let mut t_293: Big = Big::default();
let mut t_294: Big = Big::default();
let mut t_295: u64 = 0u64;
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Big = Big::default();
let mut t_299: Big = Big::default();
let mut t_300: Big = Big::default();
let mut t_301: u64 = 0u64;
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Big = Big::default();
let mut t_305: Big = Big::default();
let mut t_306: Big = Big::default();
let mut t_307: u64 = 0u64;
let mut t_308: Arc<String> = Arc::new(String::new());
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Big = Big::default();
let mut t_311: Big = Big::default();
let mut t_312: Big = Big::default();
let mut t_313: u64 = 0u64;
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Big = Big::default();
let mut t_318: Big = Big::default();
let mut t_319: Big = Big::default();
let mut t_320: u64 = 0u64;
let mut t_321: Arc<String> = Arc::new(String::new());
let mut t_322: Arc<String> = Arc::new(String::new());
let mut t_323: Arc<String> = Arc::new(String::new());
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: Big = Big::default();
let mut t_326: Big = Big::default();
let mut t_327: Big = Big::default();
let mut t_328: u64 = 0u64;
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Big = Big::default();
let mut t_331: Big = Big::default();
let mut t_332: Big = Big::default();
let mut t_333: u64 = 0u64;
let mut t_334: Arc<String> = Arc::new(String::new());
let mut t_335: Arc<String> = Arc::new(String::new());
let mut t_336: Big = Big::default();
let mut t_337: Big = Big::default();
let mut t_338: Big = Big::default();
let mut t_339: u64 = 0u64;
let mut t_340: Arc<String> = Arc::new(String::new());
let mut t_341: Arc<String> = Arc::new(String::new());
let mut t_342: Big = Big::default();
let mut t_343: Big = Big::default();
let mut t_344: Big = Big::default();
let mut t_345: u64 = 0u64;
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Arc<String> = Arc::new(String::new());
let mut t_348: Big = Big::default();
let mut t_349: Big = Big::default();
let mut t_350: Big = Big::default();
let mut t_351: u64 = 0u64;
let mut t_352: Arc<String> = Arc::new(String::new());
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Big = Big::default();
let mut t_356: Big = Big::default();
let mut t_357: Big = Big::default();
let mut t_358: u64 = 0u64;
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut r_361: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_362: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_363: Big = Big::default();
let mut t_364: Big = Big::default();
let mut t_365: u8 = 0u8;
let mut t_366: Big = Big::default();
let mut t_367: Big = Big::default();
let mut t_368: u8 = 0u8;
let mut t_369: Big = Big::default();
let mut t_370: Big = Big::default();
let mut t_371: u8 = 0u8;
let mut t_372: Big = Big::default();
let mut t_373: Big = Big::default();
let mut t_374: u8 = 0u8;
let mut t_375: Big = Big::default();
let mut t_376: Big = Big::default();
let mut t_377: u8 = 0u8;
let mut t_378: u8 = 0u8;
let mut t_379: Big = Big::default();
let mut t_380: Big = Big::default();
let mut t_381: Big = Big::default();
let mut t_382: u64 = 0u64;
let mut t_383: Arc<String> = Arc::new(String::new());
let mut t_384: Big = Big::default();
let mut t_385: Big = Big::default();
let mut t_386: u8 = 0u8;
let mut t_387: Big = Big::default();
let mut t_388: Big = Big::default();
let mut t_389: u8 = 0u8;
let mut t_390: Big = Big::default();
let mut t_391: Big = Big::default();
let mut t_392: Big = Big::default();
let mut t_393: u64 = 0u64;
let mut t_394: Arc<String> = Arc::new(String::new());
let mut t_395: Big = Big::default();
let mut t_396: Big = Big::default();
let mut t_397: u8 = 0u8;
let mut t_398: Big = Big::default();
let mut t_399: Big = Big::default();
let mut t_400: u8 = 0u8;
let mut t_401: u8 = 0u8;
let mut t_402: Big = Big::default();
let mut t_403: Big = Big::default();
let mut t_404: Big = Big::default();
let mut t_405: u64 = 0u64;
let mut t_406: Arc<String> = Arc::new(String::new());
let mut t_407: Big = Big::default();
let mut t_408: Big = Big::default();
let mut t_409: u8 = 0u8;
let mut t_410: Big = Big::default();
let mut t_411: Big = Big::default();
let mut t_412: u8 = 0u8;
let mut t_413: u8 = 0u8;
let mut t_414: Big = Big::default();
let mut t_415: Big = Big::default();
let mut t_416: Big = Big::default();
let mut t_417: u64 = 0u64;
let mut t_418: Arc<String> = Arc::new(String::new());
let mut t_419: Big = Big::default();
let mut t_420: Big = Big::default();
let mut t_421: u8 = 0u8;
let mut t_422: Big = Big::default();
let mut t_423: Big = Big::default();
let mut t_424: u8 = 0u8;
let mut t_425: u8 = 0u8;
let mut t_449: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_450: Big = Big::default();
let mut t_451: Big = Big::default();
let mut t_452: Big = Big::default();
let mut t_453: u64 = 0u64;
let mut t_454: Arc<String> = Arc::new(String::new());
let mut t_455: Big = Big::default();
let mut t_456: Big = Big::default();
let mut t_457: Big = Big::default();
let mut t_458: u64 = 0u64;
let mut t_459: Arc<String> = Arc::new(String::new());
let mut t_460: Big = Big::default();
let mut t_461: Big = Big::default();
let mut t_462: Big = Big::default();
let mut t_463: u64 = 0u64;
let mut t_464: Arc<String> = Arc::new(String::new());
let mut t_465: Big = Big::default();
let mut t_466: Big = Big::default();
let mut t_467: Big = Big::default();
let mut t_468: u64 = 0u64;
let mut t_469: Arc<String> = Arc::new(String::new());
let mut t_470: Arc<String> = Arc::new(String::new());
let mut t_471: Big = Big::default();
let mut t_472: Big = Big::default();
let mut t_473: Big = Big::default();
let mut t_474: u64 = 0u64;
let mut t_475: Arc<String> = Arc::new(String::new());
let mut t_476: Big = Big::default();
let mut t_477: Big = Big::default();
let mut t_478: Big = Big::default();
let mut t_479: u64 = 0u64;
let mut t_480: Arc<String> = Arc::new(String::new());
let mut t_481: Arc<String> = Arc::new(String::new());
let mut t_482: Big = Big::default();
let mut t_483: Big = Big::default();
let mut t_484: Big = Big::default();
let mut t_485: u64 = 0u64;
let mut t_486: Arc<String> = Arc::new(String::new());
let mut t_487: Big = Big::default();
let mut t_488: Big = Big::default();
let mut t_489: Big = Big::default();
let mut t_490: u64 = 0u64;
let mut t_491: Arc<String> = Arc::new(String::new());
let mut t_492: Arc<String> = Arc::new(String::new());
let mut t_493: Big = Big::default();
let mut t_494: Big = Big::default();
let mut t_495: Big = Big::default();
let mut t_496: u64 = 0u64;
let mut t_497: Arc<String> = Arc::new(String::new());
let mut t_498: Big = Big::default();
let mut t_499: Big = Big::default();
let mut t_500: Big = Big::default();
let mut t_501: u64 = 0u64;
let mut t_502: Arc<String> = Arc::new(String::new());
let mut t_503: Arc<String> = Arc::new(String::new());
let mut t_504: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_505: u8 = 0u8;
let mut t_506: Big = Big::default();
let mut t_507: Big = Big::default();
let mut t_508: Big = Big::default();
let mut t_509: u64 = 0u64;
let mut t_510: Arc<String> = Arc::new(String::new());
let mut t_511: Big = Big::default();
let mut t_512: Big = Big::default();
let mut t_513: Big = Big::default();
let mut t_514: u64 = 0u64;
let mut t_515: Arc<String> = Arc::new(String::new());
let mut t_516: Big = Big::default();
let mut t_517: Big = Big::default();
let mut t_518: Big = Big::default();
let mut t_519: u64 = 0u64;
let mut t_520: Arc<String> = Arc::new(String::new());
let mut t_521: Big = Big::default();
let mut t_522: Big = Big::default();
let mut t_523: Big = Big::default();
let mut t_524: u64 = 0u64;
let mut t_525: Arc<String> = Arc::new(String::new());
let mut t_526: Arc<String> = Arc::new(String::new());
let mut t_527: Big = Big::default();
let mut t_528: Big = Big::default();
let mut t_529: Big = Big::default();
let mut t_530: u64 = 0u64;
let mut t_531: Arc<String> = Arc::new(String::new());
let mut t_532: Big = Big::default();
let mut t_533: Big = Big::default();
let mut t_534: Big = Big::default();
let mut t_535: u64 = 0u64;
let mut t_536: Arc<String> = Arc::new(String::new());
let mut t_537: Arc<String> = Arc::new(String::new());
let mut t_538: Big = Big::default();
let mut t_539: Big = Big::default();
let mut t_540: Big = Big::default();
let mut t_541: u64 = 0u64;
let mut t_542: Arc<String> = Arc::new(String::new());
let mut t_543: Big = Big::default();
let mut t_544: Big = Big::default();
let mut t_545: Big = Big::default();
let mut t_546: u64 = 0u64;
let mut t_547: Arc<String> = Arc::new(String::new());
let mut t_548: Arc<String> = Arc::new(String::new());
let mut t_549: Big = Big::default();
let mut t_550: Big = Big::default();
let mut t_551: Big = Big::default();
let mut t_552: u64 = 0u64;
let mut t_553: Arc<String> = Arc::new(String::new());
let mut t_554: Big = Big::default();
let mut t_555: Big = Big::default();
let mut t_556: Big = Big::default();
let mut t_557: u64 = 0u64;
let mut t_558: Arc<String> = Arc::new(String::new());
let mut t_559: Arc<String> = Arc::new(String::new());
let mut t_560: Arc<String> = Arc::new(String::new());
let mut t_561: Big = Big::default();
let mut t_562: Big = Big::default();
let mut t_563: Big = Big::default();
let mut t_564: u64 = 0u64;
let mut t_565: Arc<String> = Arc::new(String::new());
let mut t_566: Arc<String> = Arc::new(String::new());
let mut t_567: Arc<String> = Arc::new(String::new());
let mut t_568: Big = Big::default();
let mut t_569: Big = Big::default();
let mut t_570: Big = Big::default();
let mut t_571: u64 = 0u64;
let mut t_572: Arc<String> = Arc::new(String::new());
let mut t_573: Big = Big::default();
let mut t_574: Big = Big::default();
let mut t_575: Big = Big::default();
let mut t_576: u64 = 0u64;
let mut t_577: Arc<String> = Arc::new(String::new());
let mut t_578: Big = Big::default();
let mut t_579: Big = Big::default();
let mut t_580: Big = Big::default();
let mut t_581: u64 = 0u64;
let mut t_582: Arc<String> = Arc::new(String::new());
let mut t_583: Big = Big::default();
let mut t_584: Big = Big::default();
let mut t_585: Big = Big::default();
let mut t_586: u64 = 0u64;
let mut t_587: Arc<String> = Arc::new(String::new());
let mut t_588: Arc<String> = Arc::new(String::new());
let mut t_589: Big = Big::default();
let mut t_590: Big = Big::default();
let mut t_591: Big = Big::default();
let mut t_592: u64 = 0u64;
let mut t_593: Arc<String> = Arc::new(String::new());
let mut t_594: Big = Big::default();
let mut t_595: Big = Big::default();
let mut t_596: Big = Big::default();
let mut t_597: u64 = 0u64;
let mut t_598: Arc<String> = Arc::new(String::new());
let mut t_599: Arc<String> = Arc::new(String::new());
let mut t_600: Big = Big::default();
let mut t_601: Big = Big::default();
let mut t_602: Big = Big::default();
let mut t_603: u64 = 0u64;
let mut t_604: Arc<String> = Arc::new(String::new());
let mut t_605: Big = Big::default();
let mut t_606: Big = Big::default();
let mut t_607: Big = Big::default();
let mut t_608: u64 = 0u64;
let mut t_609: Arc<String> = Arc::new(String::new());
let mut t_610: Arc<String> = Arc::new(String::new());
let mut t_611: Big = Big::default();
let mut t_612: Big = Big::default();
let mut t_613: Big = Big::default();
let mut t_614: u64 = 0u64;
let mut t_615: Arc<String> = Arc::new(String::new());
let mut t_616: Big = Big::default();
let mut t_617: Big = Big::default();
let mut t_618: Big = Big::default();
let mut t_619: u64 = 0u64;
let mut t_620: Arc<String> = Arc::new(String::new());
let mut t_621: Arc<String> = Arc::new(String::new());
let mut t_622: Arc<String> = Arc::new(String::new());
let mut t_623: Big = Big::default();
let mut t_624: Big = Big::default();
let mut t_625: Big = Big::default();
let mut t_626: u64 = 0u64;
let mut t_627: Arc<String> = Arc::new(String::new());
let mut t_628: Arc<String> = Arc::new(String::new());
let mut t_629: Arc<String> = Arc::new(String::new());
let mut t_630: Arc<String> = Arc::new(String::new());
let mut t_631: Big = Big::default();
let mut t_632: Big = Big::default();
let mut t_633: Big = Big::default();
let mut t_634: u64 = 0u64;
let mut t_635: Arc<String> = Arc::new(String::new());
let mut t_636: Big = Big::default();
let mut t_637: Big = Big::default();
let mut t_638: Big = Big::default();
let mut t_639: u64 = 0u64;
let mut t_640: Arc<String> = Arc::new(String::new());
let mut t_641: Big = Big::default();
let mut t_642: Big = Big::default();
let mut t_643: Big = Big::default();
let mut t_644: u64 = 0u64;
let mut t_645: Arc<String> = Arc::new(String::new());
let mut t_646: Big = Big::default();
let mut t_647: Big = Big::default();
let mut t_648: Big = Big::default();
let mut t_649: u64 = 0u64;
let mut t_650: Arc<String> = Arc::new(String::new());
let mut t_651: Arc<String> = Arc::new(String::new());
let mut t_652: Big = Big::default();
let mut t_653: Big = Big::default();
let mut t_654: Big = Big::default();
let mut t_655: u64 = 0u64;
let mut t_656: Arc<String> = Arc::new(String::new());
let mut t_657: Big = Big::default();
let mut t_658: Big = Big::default();
let mut t_659: Big = Big::default();
let mut t_660: u64 = 0u64;
let mut t_661: Arc<String> = Arc::new(String::new());
let mut t_662: Arc<String> = Arc::new(String::new());
let mut t_663: Big = Big::default();
let mut t_664: Big = Big::default();
let mut t_665: Big = Big::default();
let mut t_666: u64 = 0u64;
let mut t_667: Arc<String> = Arc::new(String::new());
let mut t_668: Big = Big::default();
let mut t_669: Big = Big::default();
let mut t_670: Big = Big::default();
let mut t_671: u64 = 0u64;
let mut t_672: Arc<String> = Arc::new(String::new());
let mut t_673: Arc<String> = Arc::new(String::new());
let mut t_674: Big = Big::default();
let mut t_675: Big = Big::default();
let mut t_676: Big = Big::default();
let mut t_677: u64 = 0u64;
let mut t_678: Arc<String> = Arc::new(String::new());
let mut t_679: Big = Big::default();
let mut t_680: Big = Big::default();
let mut t_681: Big = Big::default();
let mut t_682: u64 = 0u64;
let mut t_683: Arc<String> = Arc::new(String::new());
let mut t_684: Arc<String> = Arc::new(String::new());
let mut t_685: Arc<String> = Arc::new(String::new());
let mut t_686: Big = Big::default();
let mut t_687: Big = Big::default();
let mut t_688: Big = Big::default();
let mut t_689: u64 = 0u64;
let mut t_690: Arc<String> = Arc::new(String::new());
let mut t_691: Arc<String> = Arc::new(String::new());
let mut t_692: Arc<String> = Arc::new(String::new());
let mut t_693: Arc<String> = Arc::new(String::new());
let mut t_694: Big = Big::default();
let mut t_695: Big = Big::default();
let mut t_696: Big = Big::default();
let mut t_697: u64 = 0u64;
let mut t_698: Arc<String> = Arc::new(String::new());
let mut t_699: Big = Big::default();
let mut t_700: Big = Big::default();
let mut t_701: Big = Big::default();
let mut t_702: u64 = 0u64;
let mut t_703: Arc<String> = Arc::new(String::new());
let mut t_704: Big = Big::default();
let mut t_705: Big = Big::default();
let mut t_706: Big = Big::default();
let mut t_707: u64 = 0u64;
let mut t_708: Arc<String> = Arc::new(String::new());
let mut t_709: Big = Big::default();
let mut t_710: Big = Big::default();
let mut t_711: Big = Big::default();
let mut t_712: u64 = 0u64;
let mut t_713: Arc<String> = Arc::new(String::new());
let mut t_714: Arc<String> = Arc::new(String::new());
let mut t_715: Big = Big::default();
let mut t_716: Big = Big::default();
let mut t_717: Big = Big::default();
let mut t_718: u64 = 0u64;
let mut t_719: Arc<String> = Arc::new(String::new());
let mut t_720: Big = Big::default();
let mut t_721: Big = Big::default();
let mut t_722: Big = Big::default();
let mut t_723: u64 = 0u64;
let mut t_724: Arc<String> = Arc::new(String::new());
let mut t_725: Arc<String> = Arc::new(String::new());
let mut t_726: Big = Big::default();
let mut t_727: Big = Big::default();
let mut t_728: Big = Big::default();
let mut t_729: u64 = 0u64;
let mut t_730: Arc<String> = Arc::new(String::new());
let mut t_731: Big = Big::default();
let mut t_732: Big = Big::default();
let mut t_733: Big = Big::default();
let mut t_734: u64 = 0u64;
let mut t_735: Arc<String> = Arc::new(String::new());
let mut t_736: Arc<String> = Arc::new(String::new());
let mut t_737: Big = Big::default();
let mut t_738: Big = Big::default();
let mut t_739: Big = Big::default();
let mut t_740: u64 = 0u64;
let mut t_741: Arc<String> = Arc::new(String::new());
let mut t_742: Big = Big::default();
let mut t_743: Big = Big::default();
let mut t_744: Big = Big::default();
let mut t_745: u64 = 0u64;
let mut t_746: Arc<String> = Arc::new(String::new());
let mut t_747: Arc<String> = Arc::new(String::new());
let mut t_748: Arc<String> = Arc::new(String::new());
let mut t_749: Big = Big::default();
let mut t_750: Big = Big::default();
let mut t_751: Big = Big::default();
let mut t_752: u64 = 0u64;
let mut t_753: Arc<String> = Arc::new(String::new());
let mut t_754: Arc<String> = Arc::new(String::new());
let mut t_755: Arc<String> = Arc::new(String::new());
let mut t_756: Arc<String> = Arc::new(String::new());
let mut t_757: Big = Big::default();
let mut t_758: Big = Big::default();
let mut t_759: Big = Big::default();
let mut t_760: u64 = 0u64;
let mut t_761: Arc<String> = Arc::new(String::new());
let mut t_762: Big = Big::default();
let mut t_763: Big = Big::default();
let mut t_764: Big = Big::default();
let mut t_765: u64 = 0u64;
let mut t_766: Arc<String> = Arc::new(String::new());
let mut t_767: Big = Big::default();
let mut t_768: Big = Big::default();
let mut t_769: Big = Big::default();
let mut t_770: u64 = 0u64;
let mut t_771: Arc<String> = Arc::new(String::new());
let mut t_772: Big = Big::default();
let mut t_773: Big = Big::default();
let mut t_774: Big = Big::default();
let mut t_775: u64 = 0u64;
let mut t_776: Arc<String> = Arc::new(String::new());
let mut t_777: Arc<String> = Arc::new(String::new());
let mut t_778: Big = Big::default();
let mut t_779: Big = Big::default();
let mut t_780: Big = Big::default();
let mut t_781: u64 = 0u64;
let mut t_782: Arc<String> = Arc::new(String::new());
let mut t_783: Big = Big::default();
let mut t_784: Big = Big::default();
let mut t_785: Big = Big::default();
let mut t_786: u64 = 0u64;
let mut t_787: Arc<String> = Arc::new(String::new());
let mut t_788: Arc<String> = Arc::new(String::new());
let mut t_789: Big = Big::default();
let mut t_790: Big = Big::default();
let mut t_791: Big = Big::default();
let mut t_792: u64 = 0u64;
let mut t_793: Arc<String> = Arc::new(String::new());
let mut t_794: Big = Big::default();
let mut t_795: Big = Big::default();
let mut t_796: Big = Big::default();
let mut t_797: u64 = 0u64;
let mut t_798: Arc<String> = Arc::new(String::new());
let mut t_799: Arc<String> = Arc::new(String::new());
let mut t_800: Big = Big::default();
let mut t_801: Big = Big::default();
let mut t_802: Big = Big::default();
let mut t_803: u64 = 0u64;
let mut t_804: Arc<String> = Arc::new(String::new());
let mut t_805: Big = Big::default();
let mut t_806: Big = Big::default();
let mut t_807: Big = Big::default();
let mut t_808: u64 = 0u64;
let mut t_809: Arc<String> = Arc::new(String::new());
let mut t_810: Arc<String> = Arc::new(String::new());
let mut t_811: Arc<String> = Arc::new(String::new());
let mut t_812: Big = Big::default();
let mut t_813: Big = Big::default();
let mut t_814: Big = Big::default();
let mut t_815: u64 = 0u64;
let mut t_816: Arc<String> = Arc::new(String::new());
let mut t_817: Arc<String> = Arc::new(String::new());
let mut r_818: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_819: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_820: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_821: Big = Big::default();
let mut t_822: Big = Big::default();
let mut t_823: u8 = 0u8;
let mut t_824: Big = Big::default();
let mut t_825: Big = Big::default();
let mut t_826: Big = Big::default();
let mut t_827: u64 = 0u64;
let mut t_828: Arc<String> = Arc::new(String::new());
let mut t_829: Arc<String> = Arc::new(String::new());
let mut t_830: Arc<String> = Arc::new(String::new());
let mut t_831: u8 = 0u8;
let mut t_832: Big = Big::default();
let mut t_833: Big = Big::default();
let mut t_834: Big = Big::default();
let mut t_835: u64 = 0u64;
let mut t_836: Arc<String> = Arc::new(String::new());
let mut t_837: Big = Big::default();
let mut t_838: Big = Big::default();
let mut t_839: u8 = 0u8;
let mut t_840: Big = Big::default();
let mut t_841: Big = Big::default();
let mut t_842: u8 = 0u8;
let mut t_843: Big = Big::default();
let mut t_844: Big = Big::default();
let mut t_845: Big = Big::default();
let mut t_846: u64 = 0u64;
let mut t_847: Arc<String> = Arc::new(String::new());
let mut t_848: Big = Big::default();
let mut t_849: Big = Big::default();
let mut t_850: u8 = 0u8;
let mut t_851: Big = Big::default();
let mut t_852: Big = Big::default();
let mut t_853: u8 = 0u8;
let mut t_854: u8 = 0u8;
let mut t_855: Big = Big::default();
let mut t_856: Big = Big::default();
let mut t_857: Big = Big::default();
let mut t_858: u64 = 0u64;
let mut t_859: Arc<String> = Arc::new(String::new());
let mut t_860: Big = Big::default();
let mut t_861: Big = Big::default();
let mut t_862: u8 = 0u8;
let mut t_863: Big = Big::default();
let mut t_864: Big = Big::default();
let mut t_865: u8 = 0u8;
let mut t_866: u8 = 0u8;
let mut t_867: Big = Big::default();
let mut t_868: Big = Big::default();
let mut t_869: Big = Big::default();
let mut t_870: u64 = 0u64;
let mut t_871: Arc<String> = Arc::new(String::new());
let mut t_872: Big = Big::default();
let mut t_873: Big = Big::default();
let mut t_874: u8 = 0u8;
let mut t_875: Big = Big::default();
let mut t_876: Big = Big::default();
let mut t_877: u8 = 0u8;
let mut t_878: u8 = 0u8;
let mut t_902: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_903: Big = Big::default();
let mut t_904: Big = Big::default();
let mut t_905: Big = Big::default();
let mut t_906: u64 = 0u64;
let mut t_907: Arc<String> = Arc::new(String::new());
let mut t_908: Big = Big::default();
let mut t_909: Big = Big::default();
let mut t_910: Big = Big::default();
let mut t_911: u64 = 0u64;
let mut t_912: Arc<String> = Arc::new(String::new());
let mut t_913: Big = Big::default();
let mut t_914: Big = Big::default();
let mut t_915: Big = Big::default();
let mut t_916: u64 = 0u64;
let mut t_917: Arc<String> = Arc::new(String::new());
let mut t_918: Big = Big::default();
let mut t_919: Big = Big::default();
let mut t_920: Big = Big::default();
let mut t_921: u64 = 0u64;
let mut t_922: Arc<String> = Arc::new(String::new());
let mut t_923: Arc<String> = Arc::new(String::new());
let mut t_924: Big = Big::default();
let mut t_925: Big = Big::default();
let mut t_926: Big = Big::default();
let mut t_927: u64 = 0u64;
let mut t_928: Arc<String> = Arc::new(String::new());
let mut t_929: Big = Big::default();
let mut t_930: Big = Big::default();
let mut t_931: Big = Big::default();
let mut t_932: u64 = 0u64;
let mut t_933: Arc<String> = Arc::new(String::new());
let mut t_934: Arc<String> = Arc::new(String::new());
let mut t_935: Big = Big::default();
let mut t_936: Big = Big::default();
let mut t_937: Big = Big::default();
let mut t_938: u64 = 0u64;
let mut t_939: Arc<String> = Arc::new(String::new());
let mut t_940: Big = Big::default();
let mut t_941: Big = Big::default();
let mut t_942: Big = Big::default();
let mut t_943: u64 = 0u64;
let mut t_944: Arc<String> = Arc::new(String::new());
let mut t_945: Arc<String> = Arc::new(String::new());
let mut t_946: Big = Big::default();
let mut t_947: Big = Big::default();
let mut t_948: Big = Big::default();
let mut t_949: u64 = 0u64;
let mut t_950: Arc<String> = Arc::new(String::new());
let mut t_951: Big = Big::default();
let mut t_952: Big = Big::default();
let mut t_953: Big = Big::default();
let mut t_954: u64 = 0u64;
let mut t_955: Arc<String> = Arc::new(String::new());
let mut t_956: Arc<String> = Arc::new(String::new());
let mut t_957: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_958: u8 = 0u8;
let mut t_959: Big = Big::default();
let mut t_960: Big = Big::default();
let mut t_961: Big = Big::default();
let mut t_962: u64 = 0u64;
let mut t_963: Arc<String> = Arc::new(String::new());
let mut t_964: Big = Big::default();
let mut t_965: Big = Big::default();
let mut t_966: Big = Big::default();
let mut t_967: u64 = 0u64;
let mut t_968: Arc<String> = Arc::new(String::new());
let mut t_969: Big = Big::default();
let mut t_970: Big = Big::default();
let mut t_971: Big = Big::default();
let mut t_972: u64 = 0u64;
let mut t_973: Arc<String> = Arc::new(String::new());
let mut t_974: Big = Big::default();
let mut t_975: Big = Big::default();
let mut t_976: Big = Big::default();
let mut t_977: u64 = 0u64;
let mut t_978: Arc<String> = Arc::new(String::new());
let mut t_979: Arc<String> = Arc::new(String::new());
let mut t_980: Big = Big::default();
let mut t_981: Big = Big::default();
let mut t_982: Big = Big::default();
let mut t_983: u64 = 0u64;
let mut t_984: Arc<String> = Arc::new(String::new());
let mut t_985: Big = Big::default();
let mut t_986: Big = Big::default();
let mut t_987: Big = Big::default();
let mut t_988: u64 = 0u64;
let mut t_989: Arc<String> = Arc::new(String::new());
let mut t_990: Arc<String> = Arc::new(String::new());
let mut t_991: Big = Big::default();
let mut t_992: Big = Big::default();
let mut t_993: Big = Big::default();
let mut t_994: u64 = 0u64;
let mut t_995: Arc<String> = Arc::new(String::new());
let mut t_996: Big = Big::default();
let mut t_997: Big = Big::default();
let mut t_998: Big = Big::default();
let mut t_999: u64 = 0u64;
let mut t_1000: Arc<String> = Arc::new(String::new());
let mut t_1001: Arc<String> = Arc::new(String::new());
let mut t_1002: Big = Big::default();
let mut t_1003: Big = Big::default();
let mut t_1004: Big = Big::default();
let mut t_1005: u64 = 0u64;
let mut t_1006: Arc<String> = Arc::new(String::new());
let mut t_1007: Big = Big::default();
let mut t_1008: Big = Big::default();
let mut t_1009: Big = Big::default();
let mut t_1010: u64 = 0u64;
let mut t_1011: Arc<String> = Arc::new(String::new());
let mut t_1012: Arc<String> = Arc::new(String::new());
let mut t_1013: Arc<String> = Arc::new(String::new());
let mut t_1014: Big = Big::default();
let mut t_1015: Big = Big::default();
let mut t_1016: Big = Big::default();
let mut t_1017: u64 = 0u64;
let mut t_1018: Arc<String> = Arc::new(String::new());
let mut t_1019: Arc<String> = Arc::new(String::new());
let mut t_1020: Arc<String> = Arc::new(String::new());
let mut t_1021: Big = Big::default();
let mut t_1022: Big = Big::default();
let mut t_1023: Big = Big::default();
let mut t_1024: u64 = 0u64;
let mut t_1025: Arc<String> = Arc::new(String::new());
let mut t_1026: Big = Big::default();
let mut t_1027: Big = Big::default();
let mut t_1028: Big = Big::default();
let mut t_1029: u64 = 0u64;
let mut t_1030: Arc<String> = Arc::new(String::new());
let mut t_1031: Big = Big::default();
let mut t_1032: Big = Big::default();
let mut t_1033: Big = Big::default();
let mut t_1034: u64 = 0u64;
let mut t_1035: Arc<String> = Arc::new(String::new());
let mut t_1036: Big = Big::default();
let mut t_1037: Big = Big::default();
let mut t_1038: Big = Big::default();
let mut t_1039: u64 = 0u64;
let mut t_1040: Arc<String> = Arc::new(String::new());
let mut t_1041: Arc<String> = Arc::new(String::new());
let mut t_1042: Big = Big::default();
let mut t_1043: Big = Big::default();
let mut t_1044: Big = Big::default();
let mut t_1045: u64 = 0u64;
let mut t_1046: Arc<String> = Arc::new(String::new());
let mut t_1047: Big = Big::default();
let mut t_1048: Big = Big::default();
let mut t_1049: Big = Big::default();
let mut t_1050: u64 = 0u64;
let mut t_1051: Arc<String> = Arc::new(String::new());
let mut t_1052: Arc<String> = Arc::new(String::new());
let mut t_1053: Big = Big::default();
let mut t_1054: Big = Big::default();
let mut t_1055: Big = Big::default();
let mut t_1056: u64 = 0u64;
let mut t_1057: Arc<String> = Arc::new(String::new());
let mut t_1058: Big = Big::default();
let mut t_1059: Big = Big::default();
let mut t_1060: Big = Big::default();
let mut t_1061: u64 = 0u64;
let mut t_1062: Arc<String> = Arc::new(String::new());
let mut t_1063: Arc<String> = Arc::new(String::new());
let mut t_1064: Big = Big::default();
let mut t_1065: Big = Big::default();
let mut t_1066: Big = Big::default();
let mut t_1067: u64 = 0u64;
let mut t_1068: Arc<String> = Arc::new(String::new());
let mut t_1069: Big = Big::default();
let mut t_1070: Big = Big::default();
let mut t_1071: Big = Big::default();
let mut t_1072: u64 = 0u64;
let mut t_1073: Arc<String> = Arc::new(String::new());
let mut t_1074: Arc<String> = Arc::new(String::new());
let mut t_1075: Arc<String> = Arc::new(String::new());
let mut t_1076: Big = Big::default();
let mut t_1077: Big = Big::default();
let mut t_1078: Big = Big::default();
let mut t_1079: u64 = 0u64;
let mut t_1080: Arc<String> = Arc::new(String::new());
let mut t_1081: Arc<String> = Arc::new(String::new());
let mut t_1082: Arc<String> = Arc::new(String::new());
let mut t_1083: Arc<String> = Arc::new(String::new());
let mut t_1084: Big = Big::default();
let mut t_1085: Big = Big::default();
let mut t_1086: Big = Big::default();
let mut t_1087: u64 = 0u64;
let mut t_1088: Arc<String> = Arc::new(String::new());
let mut t_1089: Big = Big::default();
let mut t_1090: Big = Big::default();
let mut t_1091: Big = Big::default();
let mut t_1092: u64 = 0u64;
let mut t_1093: Arc<String> = Arc::new(String::new());
let mut t_1094: Big = Big::default();
let mut t_1095: Big = Big::default();
let mut t_1096: Big = Big::default();
let mut t_1097: u64 = 0u64;
let mut t_1098: Arc<String> = Arc::new(String::new());
let mut t_1099: Big = Big::default();
let mut t_1100: Big = Big::default();
let mut t_1101: Big = Big::default();
let mut t_1102: u64 = 0u64;
let mut t_1103: Arc<String> = Arc::new(String::new());
let mut t_1104: Arc<String> = Arc::new(String::new());
let mut t_1105: Big = Big::default();
let mut t_1106: Big = Big::default();
let mut t_1107: Big = Big::default();
let mut t_1108: u64 = 0u64;
let mut t_1109: Arc<String> = Arc::new(String::new());
let mut t_1110: Big = Big::default();
let mut t_1111: Big = Big::default();
let mut t_1112: Big = Big::default();
let mut t_1113: u64 = 0u64;
let mut t_1114: Arc<String> = Arc::new(String::new());
let mut t_1115: Arc<String> = Arc::new(String::new());
let mut t_1116: Big = Big::default();
let mut t_1117: Big = Big::default();
let mut t_1118: Big = Big::default();
let mut t_1119: u64 = 0u64;
let mut t_1120: Arc<String> = Arc::new(String::new());
let mut t_1121: Big = Big::default();
let mut t_1122: Big = Big::default();
let mut t_1123: Big = Big::default();
let mut t_1124: u64 = 0u64;
let mut t_1125: Arc<String> = Arc::new(String::new());
let mut t_1126: Arc<String> = Arc::new(String::new());
let mut t_1127: Big = Big::default();
let mut t_1128: Big = Big::default();
let mut t_1129: Big = Big::default();
let mut t_1130: u64 = 0u64;
let mut t_1131: Arc<String> = Arc::new(String::new());
let mut t_1132: Big = Big::default();
let mut t_1133: Big = Big::default();
let mut t_1134: Big = Big::default();
let mut t_1135: u64 = 0u64;
let mut t_1136: Arc<String> = Arc::new(String::new());
let mut t_1137: Arc<String> = Arc::new(String::new());
let mut t_1138: Arc<String> = Arc::new(String::new());
let mut t_1139: Big = Big::default();
let mut t_1140: Big = Big::default();
let mut t_1141: Big = Big::default();
let mut t_1142: u64 = 0u64;
let mut t_1143: Arc<String> = Arc::new(String::new());
let mut t_1144: Arc<String> = Arc::new(String::new());
let mut t_1145: Arc<String> = Arc::new(String::new());
let mut t_1146: Arc<String> = Arc::new(String::new());
let mut t_1147: Big = Big::default();
let mut t_1148: Big = Big::default();
let mut t_1149: Big = Big::default();
let mut t_1150: u64 = 0u64;
let mut t_1151: Arc<String> = Arc::new(String::new());
let mut t_1152: Big = Big::default();
let mut t_1153: Big = Big::default();
let mut t_1154: Big = Big::default();
let mut t_1155: u64 = 0u64;
let mut t_1156: Arc<String> = Arc::new(String::new());
let mut t_1157: Big = Big::default();
let mut t_1158: Big = Big::default();
let mut t_1159: Big = Big::default();
let mut t_1160: u64 = 0u64;
let mut t_1161: Arc<String> = Arc::new(String::new());
let mut t_1162: Big = Big::default();
let mut t_1163: Big = Big::default();
let mut t_1164: Big = Big::default();
let mut t_1165: u64 = 0u64;
let mut t_1166: Arc<String> = Arc::new(String::new());
let mut t_1167: Arc<String> = Arc::new(String::new());
let mut t_1168: Big = Big::default();
let mut t_1169: Big = Big::default();
let mut t_1170: Big = Big::default();
let mut t_1171: u64 = 0u64;
let mut t_1172: Arc<String> = Arc::new(String::new());
let mut t_1173: Big = Big::default();
let mut t_1174: Big = Big::default();
let mut t_1175: Big = Big::default();
let mut t_1176: u64 = 0u64;
let mut t_1177: Arc<String> = Arc::new(String::new());
let mut t_1178: Arc<String> = Arc::new(String::new());
let mut t_1179: Big = Big::default();
let mut t_1180: Big = Big::default();
let mut t_1181: Big = Big::default();
let mut t_1182: u64 = 0u64;
let mut t_1183: Arc<String> = Arc::new(String::new());
let mut t_1184: Big = Big::default();
let mut t_1185: Big = Big::default();
let mut t_1186: Big = Big::default();
let mut t_1187: u64 = 0u64;
let mut t_1188: Arc<String> = Arc::new(String::new());
let mut t_1189: Arc<String> = Arc::new(String::new());
let mut t_1190: Big = Big::default();
let mut t_1191: Big = Big::default();
let mut t_1192: Big = Big::default();
let mut t_1193: u64 = 0u64;
let mut t_1194: Arc<String> = Arc::new(String::new());
let mut t_1195: Big = Big::default();
let mut t_1196: Big = Big::default();
let mut t_1197: Big = Big::default();
let mut t_1198: u64 = 0u64;
let mut t_1199: Arc<String> = Arc::new(String::new());
let mut t_1200: Arc<String> = Arc::new(String::new());
let mut t_1201: Arc<String> = Arc::new(String::new());
let mut t_1202: Big = Big::default();
let mut t_1203: Big = Big::default();
let mut t_1204: Big = Big::default();
let mut t_1205: u64 = 0u64;
let mut t_1206: Arc<String> = Arc::new(String::new());
let mut t_1207: Arc<String> = Arc::new(String::new());
let mut t_1208: Arc<String> = Arc::new(String::new());
let mut t_1209: Arc<String> = Arc::new(String::new());
let mut t_1210: Big = Big::default();
let mut t_1211: Big = Big::default();
let mut t_1212: Big = Big::default();
let mut t_1213: u64 = 0u64;
let mut t_1214: Arc<String> = Arc::new(String::new());
let mut t_1215: Big = Big::default();
let mut t_1216: Big = Big::default();
let mut t_1217: Big = Big::default();
let mut t_1218: u64 = 0u64;
let mut t_1219: Arc<String> = Arc::new(String::new());
let mut t_1220: Big = Big::default();
let mut t_1221: Big = Big::default();
let mut t_1222: Big = Big::default();
let mut t_1223: u64 = 0u64;
let mut t_1224: Arc<String> = Arc::new(String::new());
let mut t_1225: Big = Big::default();
let mut t_1226: Big = Big::default();
let mut t_1227: Big = Big::default();
let mut t_1228: u64 = 0u64;
let mut t_1229: Arc<String> = Arc::new(String::new());
let mut t_1230: Arc<String> = Arc::new(String::new());
let mut t_1231: Big = Big::default();
let mut t_1232: Big = Big::default();
let mut t_1233: Big = Big::default();
let mut t_1234: u64 = 0u64;
let mut t_1235: Arc<String> = Arc::new(String::new());
let mut t_1236: Big = Big::default();
let mut t_1237: Big = Big::default();
let mut t_1238: Big = Big::default();
let mut t_1239: u64 = 0u64;
let mut t_1240: Arc<String> = Arc::new(String::new());
let mut t_1241: Arc<String> = Arc::new(String::new());
let mut t_1242: Big = Big::default();
let mut t_1243: Big = Big::default();
let mut t_1244: Big = Big::default();
let mut t_1245: u64 = 0u64;
let mut t_1246: Arc<String> = Arc::new(String::new());
let mut t_1247: Big = Big::default();
let mut t_1248: Big = Big::default();
let mut t_1249: Big = Big::default();
let mut t_1250: u64 = 0u64;
let mut t_1251: Arc<String> = Arc::new(String::new());
let mut t_1252: Arc<String> = Arc::new(String::new());
let mut t_1253: Big = Big::default();
let mut t_1254: Big = Big::default();
let mut t_1255: Big = Big::default();
let mut t_1256: u64 = 0u64;
let mut t_1257: Arc<String> = Arc::new(String::new());
let mut t_1258: Big = Big::default();
let mut t_1259: Big = Big::default();
let mut t_1260: Big = Big::default();
let mut t_1261: u64 = 0u64;
let mut t_1262: Arc<String> = Arc::new(String::new());
let mut t_1263: Arc<String> = Arc::new(String::new());
let mut t_1264: Arc<String> = Arc::new(String::new());
let mut t_1265: Big = Big::default();
let mut t_1266: Big = Big::default();
let mut t_1267: Big = Big::default();
let mut t_1268: u64 = 0u64;
let mut t_1269: Arc<String> = Arc::new(String::new());
let mut t_1270: Arc<String> = Arc::new(String::new());
let mut r_1271: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1272: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1273: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1274: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1275: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1276: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1277: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1278: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1279: Arc<String> = Arc::new(String::new());
let mut t_1280: Arc<String> = Arc::new(String::new());
let mut t_1281: Arc<String> = Arc::new(String::new());
let mut v_1282: Arc<String> = Arc::new(String::new());
let mut t_1283: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1284: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_1285: Tstrata_types_Result_d3421c51 = Tstrata_types_Result_d3421c51::__nm_zero();
let mut v_1286: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_1287: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut v_1288: Arc<String> = Arc::new(String::new());
let mut r_1289: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut v_1290: Arc<String> = Arc::new(String::new());
let mut r_1291: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut v_1292: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_1293: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_1294: Tstd_Set_0b61d4a8 = Tstd_Set_0b61d4a8::__nm_zero();
let mut t_1295: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_1296: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut v_1297: Arc<String> = Arc::new(String::new());
let mut r_1298: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut r_1299: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut r_1300: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut v_1301: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut v_1303: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1304: Big = Big::default();
let mut t_1305: Big = Big::default();
let mut t_1306: u8 = 0u8;
let mut t_1307: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut t_1308: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut t_1309: Arc<String> = Arc::new(String::new());
let mut t_1310: u64 = 0u64;
let mut t_1311: u64 = 0u64;
let mut v_1313: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1314: Tstrata_types_Result_46ef12a2 = Tstrata_types_Result_46ef12a2::__nm_zero();
let mut v_1315: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_1316: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1317: Arc<String> = Arc::new(String::new());
let mut r_1318: Tstrata_types_Result_142d2a70 = Tstrata_types_Result_142d2a70::__nm_zero();
let mut v_1319: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1320: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut v_1321: Arc<String> = Arc::new(String::new());
let mut r_1322: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut v_1323: Arc<String> = Arc::new(String::new());
let mut r_1324: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut v_1325: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1326: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_1327: Tstd_Set_518d1d98 = Tstd_Set_518d1d98::__nm_zero();
let mut t_1328: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1329: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut v_1330: Arc<String> = Arc::new(String::new());
let mut r_1331: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut r_1332: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut r_1333: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut v_1334: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut v_1336: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1337: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut t_1338: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut t_1339: Arc<String> = Arc::new(String::new());
let mut t_1340: u64 = 0u64;
let mut t_1341: u64 = 0u64;
let mut v_1343: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1344: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_1345: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1346: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1347: Arc<String> = Arc::new(String::new());
let mut r_1348: Tstrata_types_Result_b458f903 = Tstrata_types_Result_b458f903::__nm_zero();
let mut v_1349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1350: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_1351: Arc<String> = Arc::new(String::new());
let mut r_1352: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut v_1353: Arc<String> = Arc::new(String::new());
let mut r_1354: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut v_1355: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1356: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1357: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_1358: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1359: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_1360: Arc<String> = Arc::new(String::new());
let mut r_1361: Tstrata_types_Result_b7cb754b = Tstrata_types_Result_b7cb754b::__nm_zero();
let mut r_1362: Tstrata_types_Result_b7cb754b = Tstrata_types_Result_b7cb754b::__nm_zero();
let mut v_1363: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_1365: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1366: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut t_1367: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut t_1368: Arc<String> = Arc::new(String::new());
let mut t_1369: u64 = 0u64;
let mut t_1370: u64 = 0u64;
let mut v_1372: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1373: Tstrata_types_Result_e73f096c = Tstrata_types_Result_e73f096c::__nm_zero();
let mut v_1374: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_1375: Arc<String> = Arc::new(String::new());
let mut t_1376: u8 = 0u8;
let mut t_1377: Arc<String> = Arc::new(String::new());
let mut t_1378: Arc<String> = Arc::new(String::new());
let mut t_1379: Arc<String> = Arc::new(String::new());
let mut t_1380: Arc<String> = Arc::new(String::new());
let mut t_1381: Arc<String> = Arc::new(String::new());
let mut t_1384: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_1385: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1386: u8 = 0u8;
let mut t_1387: Arc<String> = Arc::new(String::new());
let mut t_1388: Arc<String> = Arc::new(String::new());
let mut t_1389: Arc<String> = Arc::new(String::new());
let mut t_1390: Arc<String> = Arc::new(String::new());
let mut t_1391: Arc<String> = Arc::new(String::new());
let mut t_1392: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1393: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1394: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1395: Arc<String> = Arc::new(String::new());
let mut t_1396: u64 = 0u64;
let mut t_1397: u64 = 0u64;
let mut v_1399: Arc<String> = Arc::new(String::new());
let mut t_1400: Arc<String> = Arc::new(String::new());
let mut t_1401: Arc<String> = Arc::new(String::new());
let mut t_1402: Arc<String> = Arc::new(String::new());
let mut r_1403: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1404: Arc<String> = Arc::new(String::new());
let mut r_1405: Arc<String> = Arc::new(String::new());
let mut t_1406: Arc<String> = Arc::new(String::new());
let mut r_1407: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut r_1408: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut v_1409: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1410: Arc<String> = Arc::new(String::new());
let mut t_1411: Arc<String> = Arc::new(String::new());
let mut t_1412: Arc<String> = Arc::new(String::new());
let mut t_1413: Arc<String> = Arc::new(String::new());
let mut t_1414: Arc<String> = Arc::new(String::new());
let mut r_1415: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut v_1416: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_1417: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut v_1418: Arc<String> = Arc::new(String::new());
let mut r_1419: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut v_1420: Arc<String> = Arc::new(String::new());
let mut r_1421: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut v_1422: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1423: Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_EventKind| -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>);
let mut t_1424: Tstd_Set_e3297a79 = Tstd_Set_e3297a79::__nm_zero();
let mut t_1425: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1426: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut v_1427: Arc<String> = Arc::new(String::new());
let mut r_1428: Tstrata_types_Result_c0ed982e = Tstrata_types_Result_c0ed982e::__nm_zero();
let mut r_1429: Tstrata_types_Result_c0ed982e = Tstrata_types_Result_c0ed982e::__nm_zero();
let mut v_1430: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut v_1431: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1432: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_1433: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_1434: Arc<String> = Arc::new(String::new());
let mut t_1435: u64 = 0u64;
let mut t_1436: u64 = 0u64;
let mut v_1438: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1439: Big = Big::default();
let mut t_1440: Big = Big::default();
let mut t_1441: u8 = 0u8;
let mut t_1442: Big = Big::default();
let mut t_1443: Big = Big::default();
let mut t_1444: u8 = 0u8;
let mut t_1445: u8 = 0u8;
let mut r_1446: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1447: Arc<String> = Arc::new(String::new());
let mut t_1448: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_1449: Arc<String> = Arc::new(String::new());
let mut r_1450: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_1451: Arc<String> = Arc::new(String::new());
let mut r_1452: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_1453: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1454: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1455: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1456: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1457: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut v_1458: Arc<String> = Arc::new(String::new());
let mut r_1459: Tstrata_types_Result_ec18d034 = Tstrata_types_Result_ec18d034::__nm_zero();
let mut r_1460: Tstrata_types_Result_ec18d034 = Tstrata_types_Result_ec18d034::__nm_zero();
let mut v_1461: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_1462: Tstrata_types_Selector = Tstrata_types_Selector::__nm_zero();
let mut v_1463: Arc<String> = Arc::new(String::new());
let mut r_1464: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1465: Arc<String> = Arc::new(String::new());
let mut r_1466: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1467: Arc<String> = Arc::new(String::new());
let mut r_1468: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1469: Arc<String> = Arc::new(String::new());
let mut r_1470: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1471: Arc<String> = Arc::new(String::new());
let mut r_1472: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
{ let __nm_s = cp_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1300 = k_strata_substrate_subscribe_Selector_from_db4326ae_k9b2cd31d();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_5 = __f0;
t_6 = __nm_bofu((((v_5.len() as u64)) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
r_1299 = k_strata_substrate_subscribe_Selector_from_db4326ae_k8e8e6540();
} else {
t_9 = k_strata_substrate_subscribe_Selector_from_db4326ae_kb03c0ff0();
t_10 = t_9;
t_12 = 0u64;
t_13 = (v_5.len() as u64);
'l_L_14: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = v_5[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
v_15 = __f0;
t_16 = k_std_str_is_ascii_64b7761e(t_11.clone());
if (t_16) != 0 {
t_17 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
t_18 = Big::S(32i64);
t_19 = __nm_beq(t_17, t_18);
if (t_19) != 0 {
t_43 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_20(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_44 = k_std_str_bytes_33c0a508(t_11.clone());
t_45 = k_std_array_all_2c953a97_u(t_43, t_44);
if (t_45) != 0 {
t_46 = k_std_str_lower_ascii_e68674d5(t_11.clone());
t_47 = Big::S(0i64);
t_48 = Big::S(8i64);
t_49 = __nm_bofu(((__nm_sblen(&*{t_46.clone()})) as u128));
if (((__nm_blt(t_47.clone(), Big::S(0i64))) | (((__nm_blt(t_48.clone(), Big::S(0i64))) | (((__nm_blt(t_49.clone(), t_47.clone())) | (__nm_blt(__nm_bsub(t_49.clone(), t_47.clone()), t_48.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_50 = (((__nm_btos(t_47.clone())) as u64)).wrapping_add(((__nm_btos(t_48.clone())) as u64));
if ((((((__nm_sbound(&*{t_46.clone()}, ((__nm_btos(t_47.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_46.clone()}, t_50)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_51 = __nm_sslice(&*{t_46}, ((__nm_btos(t_47)) as u64), ((__nm_btos(t_48)) as u64));
t_52 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = k_std_str_lower_ascii_e68674d5(t_11.clone());
t_55 = Big::S(8i64);
t_56 = Big::S(4i64);
t_57 = __nm_bofu(((__nm_sblen(&*{t_54.clone()})) as u128));
if (((__nm_blt(t_55.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), t_55.clone())) | (__nm_blt(__nm_bsub(t_57.clone(), t_55.clone()), t_56.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_58 = (((__nm_btos(t_55.clone())) as u64)).wrapping_add(((__nm_btos(t_56.clone())) as u64));
if ((((((__nm_sbound(&*{t_54.clone()}, ((__nm_btos(t_55.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_54.clone()}, t_58)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_59 = __nm_sslice(&*{t_54}, ((__nm_btos(t_55)) as u64), ((__nm_btos(t_56)) as u64));
t_60 = __nm_cat(t_53, &*{t_59});
t_61 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_std_str_lower_ascii_e68674d5(t_11.clone());
t_64 = Big::S(12i64);
t_65 = Big::S(4i64);
t_66 = __nm_bofu(((__nm_sblen(&*{t_63.clone()})) as u128));
if (((__nm_blt(t_64.clone(), Big::S(0i64))) | (((__nm_blt(t_65.clone(), Big::S(0i64))) | (((__nm_blt(t_66.clone(), t_64.clone())) | (__nm_blt(__nm_bsub(t_66.clone(), t_64.clone()), t_65.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_67 = (((__nm_btos(t_64.clone())) as u64)).wrapping_add(((__nm_btos(t_65.clone())) as u64));
if ((((((__nm_sbound(&*{t_63.clone()}, ((__nm_btos(t_64.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_63.clone()}, t_67)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_68 = __nm_sslice(&*{t_63}, ((__nm_btos(t_64)) as u64), ((__nm_btos(t_65)) as u64));
t_69 = __nm_cat(t_62, &*{t_68});
t_70 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = k_std_str_lower_ascii_e68674d5(t_11.clone());
t_73 = Big::S(16i64);
t_74 = Big::S(4i64);
t_75 = __nm_bofu(((__nm_sblen(&*{t_72.clone()})) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), t_73.clone())) | (__nm_blt(__nm_bsub(t_75.clone(), t_73.clone()), t_74.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_76 = (((__nm_btos(t_73.clone())) as u64)).wrapping_add(((__nm_btos(t_74.clone())) as u64));
if ((((((__nm_sbound(&*{t_72.clone()}, ((__nm_btos(t_73.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_72.clone()}, t_76)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_77 = __nm_sslice(&*{t_72}, ((__nm_btos(t_73)) as u64), ((__nm_btos(t_74)) as u64));
t_78 = __nm_cat(t_71, &*{t_77});
t_79 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_std_str_lower_ascii_e68674d5(t_11.clone());
t_82 = Big::S(20i64);
t_83 = Big::S(12i64);
t_84 = __nm_bofu(((__nm_sblen(&*{t_81.clone()})) as u128));
if (((__nm_blt(t_82.clone(), Big::S(0i64))) | (((__nm_blt(t_83.clone(), Big::S(0i64))) | (((__nm_blt(t_84.clone(), t_82.clone())) | (__nm_blt(__nm_bsub(t_84.clone(), t_82.clone()), t_83.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_85 = (((__nm_btos(t_82.clone())) as u64)).wrapping_add(((__nm_btos(t_83.clone())) as u64));
if ((((((__nm_sbound(&*{t_81.clone()}, ((__nm_btos(t_82.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_81.clone()}, t_85)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_86 = __nm_sslice(&*{t_81}, ((__nm_btos(t_82)) as u64), ((__nm_btos(t_83)) as u64));
t_87 = __nm_cat(t_80, &*{t_86});
r_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_87)) };
} else {
r_88 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
r_1277 = r_88;
} else {
t_89 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
t_90 = Big::S(36i64);
t_91 = __nm_beq(t_89, t_90);
if (t_91) != 0 {
t_92 = Big::S(8i64);
t_93 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_92.clone(), Big::S(0i64))) | (__nm_ble(t_93, t_92.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_94 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_92)) as u64));
t_95 = __nm_bofu(((t_94) as u128));
t_96 = Big::S(45i64);
t_97 = __nm_beq(t_95, t_96);
t_98 = Big::S(13i64);
t_99 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_98.clone(), Big::S(0i64))) | (__nm_ble(t_99, t_98.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_100 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_98)) as u64));
t_101 = __nm_bofu(((t_100) as u128));
t_102 = Big::S(45i64);
t_103 = __nm_beq(t_101, t_102);
t_104 = ((t_97) & (t_103));
t_105 = Big::S(18i64);
t_106 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_105.clone(), Big::S(0i64))) | (__nm_ble(t_106, t_105.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_107 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_105)) as u64));
t_108 = __nm_bofu(((t_107) as u128));
t_109 = Big::S(45i64);
t_110 = __nm_beq(t_108, t_109);
t_111 = ((t_104) & (t_110));
t_112 = Big::S(23i64);
t_113 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_112.clone(), Big::S(0i64))) | (__nm_ble(t_113, t_112.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_114 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_112)) as u64));
t_115 = __nm_bofu(((t_114) as u128));
t_116 = Big::S(45i64);
t_117 = __nm_beq(t_115, t_116);
t_118 = ((t_111) & (t_117));
if (t_118) != 0 {
t_142 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_119(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_143 = Big::S(0i64);
t_144 = Big::S(8i64);
t_145 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_143.clone(), Big::S(0i64))) | (((__nm_blt(t_144.clone(), Big::S(0i64))) | (((__nm_blt(t_145.clone(), t_143.clone())) | (__nm_blt(__nm_bsub(t_145.clone(), t_143.clone()), t_144.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_146 = (((__nm_btos(t_143.clone())) as u64)).wrapping_add(((__nm_btos(t_144.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_143.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_146)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_147 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_143)) as u64), ((__nm_btos(t_144)) as u64));
t_148 = Big::S(9i64);
t_149 = Big::S(4i64);
t_150 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_148.clone(), Big::S(0i64))) | (((__nm_blt(t_149.clone(), Big::S(0i64))) | (((__nm_blt(t_150.clone(), t_148.clone())) | (__nm_blt(__nm_bsub(t_150.clone(), t_148.clone()), t_149.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_151 = (((__nm_btos(t_148.clone())) as u64)).wrapping_add(((__nm_btos(t_149.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_148.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_151)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_152 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_148)) as u64), ((__nm_btos(t_149)) as u64));
t_153 = __nm_cat(t_147, &*{t_152});
t_154 = Big::S(14i64);
t_155 = Big::S(4i64);
t_156 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_154.clone(), Big::S(0i64))) | (((__nm_blt(t_155.clone(), Big::S(0i64))) | (((__nm_blt(t_156.clone(), t_154.clone())) | (__nm_blt(__nm_bsub(t_156.clone(), t_154.clone()), t_155.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_157 = (((__nm_btos(t_154.clone())) as u64)).wrapping_add(((__nm_btos(t_155.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_154.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_157)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_158 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_154)) as u64), ((__nm_btos(t_155)) as u64));
t_159 = __nm_cat(t_153, &*{t_158});
t_160 = Big::S(19i64);
t_161 = Big::S(4i64);
t_162 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_160.clone(), Big::S(0i64))) | (((__nm_blt(t_161.clone(), Big::S(0i64))) | (((__nm_blt(t_162.clone(), t_160.clone())) | (__nm_blt(__nm_bsub(t_162.clone(), t_160.clone()), t_161.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_163 = (((__nm_btos(t_160.clone())) as u64)).wrapping_add(((__nm_btos(t_161.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_160.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_163)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_164 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_160)) as u64), ((__nm_btos(t_161)) as u64));
t_165 = __nm_cat(t_159, &*{t_164});
t_166 = Big::S(24i64);
t_167 = Big::S(12i64);
t_168 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_166.clone(), Big::S(0i64))) | (((__nm_blt(t_167.clone(), Big::S(0i64))) | (((__nm_blt(t_168.clone(), t_166.clone())) | (__nm_blt(__nm_bsub(t_168.clone(), t_166.clone()), t_167.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_169 = (((__nm_btos(t_166.clone())) as u64)).wrapping_add(((__nm_btos(t_167.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_166.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_169)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_170 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_166)) as u64), ((__nm_btos(t_167)) as u64));
t_171 = __nm_cat(t_165, &*{t_170});
t_172 = k_std_str_bytes_33c0a508(t_171);
t_173 = k_std_array_all_2c953a97_u(t_142, t_172);
if (t_173) != 0 {
t_174 = Big::S(0i64);
t_175 = Big::S(8i64);
t_176 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_174.clone(), Big::S(0i64))) | (((__nm_blt(t_175.clone(), Big::S(0i64))) | (((__nm_blt(t_176.clone(), t_174.clone())) | (__nm_blt(__nm_bsub(t_176.clone(), t_174.clone()), t_175.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_177 = (((__nm_btos(t_174.clone())) as u64)).wrapping_add(((__nm_btos(t_175.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_174.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_177)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_178 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_174)) as u64), ((__nm_btos(t_175)) as u64));
t_179 = Big::S(9i64);
t_180 = Big::S(4i64);
t_181 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_179.clone(), Big::S(0i64))) | (((__nm_blt(t_180.clone(), Big::S(0i64))) | (((__nm_blt(t_181.clone(), t_179.clone())) | (__nm_blt(__nm_bsub(t_181.clone(), t_179.clone()), t_180.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_182 = (((__nm_btos(t_179.clone())) as u64)).wrapping_add(((__nm_btos(t_180.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_179.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_182)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_183 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_179)) as u64), ((__nm_btos(t_180)) as u64));
t_184 = __nm_cat(t_178, &*{t_183});
t_185 = Big::S(14i64);
t_186 = Big::S(4i64);
t_187 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_185.clone(), Big::S(0i64))) | (((__nm_blt(t_186.clone(), Big::S(0i64))) | (((__nm_blt(t_187.clone(), t_185.clone())) | (__nm_blt(__nm_bsub(t_187.clone(), t_185.clone()), t_186.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_188 = (((__nm_btos(t_185.clone())) as u64)).wrapping_add(((__nm_btos(t_186.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_185.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_188)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_189 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_185)) as u64), ((__nm_btos(t_186)) as u64));
t_190 = __nm_cat(t_184, &*{t_189});
t_191 = Big::S(19i64);
t_192 = Big::S(4i64);
t_193 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_191.clone(), Big::S(0i64))) | (((__nm_blt(t_192.clone(), Big::S(0i64))) | (((__nm_blt(t_193.clone(), t_191.clone())) | (__nm_blt(__nm_bsub(t_193.clone(), t_191.clone()), t_192.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_194 = (((__nm_btos(t_191.clone())) as u64)).wrapping_add(((__nm_btos(t_192.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_191.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_194)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_195 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_191)) as u64), ((__nm_btos(t_192)) as u64));
t_196 = __nm_cat(t_190, &*{t_195});
t_197 = Big::S(24i64);
t_198 = Big::S(12i64);
t_199 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_197.clone(), Big::S(0i64))) | (((__nm_blt(t_198.clone(), Big::S(0i64))) | (((__nm_blt(t_199.clone(), t_197.clone())) | (__nm_blt(__nm_bsub(t_199.clone(), t_197.clone()), t_198.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_200 = (((__nm_btos(t_197.clone())) as u64)).wrapping_add(((__nm_btos(t_198.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_197.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_200)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_201 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_197)) as u64), ((__nm_btos(t_198)) as u64));
t_202 = __nm_cat(t_196, &*{t_201});
t_203 = k_std_str_lower_ascii_e68674d5(t_202);
t_204 = Big::S(0i64);
t_205 = Big::S(8i64);
t_206 = __nm_bofu(((__nm_sblen(&*{t_203.clone()})) as u128));
if (((__nm_blt(t_204.clone(), Big::S(0i64))) | (((__nm_blt(t_205.clone(), Big::S(0i64))) | (((__nm_blt(t_206.clone(), t_204.clone())) | (__nm_blt(__nm_bsub(t_206.clone(), t_204.clone()), t_205.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_207 = (((__nm_btos(t_204.clone())) as u64)).wrapping_add(((__nm_btos(t_205.clone())) as u64));
if ((((((__nm_sbound(&*{t_203.clone()}, ((__nm_btos(t_204.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_203.clone()}, t_207)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_208 = __nm_sslice(&*{t_203}, ((__nm_btos(t_204)) as u64), ((__nm_btos(t_205)) as u64));
t_209 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_210 = __nm_cat(t_208, &*{t_209});
t_211 = Big::S(0i64);
t_212 = Big::S(8i64);
t_213 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_211.clone(), Big::S(0i64))) | (((__nm_blt(t_212.clone(), Big::S(0i64))) | (((__nm_blt(t_213.clone(), t_211.clone())) | (__nm_blt(__nm_bsub(t_213.clone(), t_211.clone()), t_212.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_214 = (((__nm_btos(t_211.clone())) as u64)).wrapping_add(((__nm_btos(t_212.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_211.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_214)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_215 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_211)) as u64), ((__nm_btos(t_212)) as u64));
t_216 = Big::S(9i64);
t_217 = Big::S(4i64);
t_218 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_216.clone(), Big::S(0i64))) | (((__nm_blt(t_217.clone(), Big::S(0i64))) | (((__nm_blt(t_218.clone(), t_216.clone())) | (__nm_blt(__nm_bsub(t_218.clone(), t_216.clone()), t_217.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_219 = (((__nm_btos(t_216.clone())) as u64)).wrapping_add(((__nm_btos(t_217.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_216.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_219)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_220 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_216)) as u64), ((__nm_btos(t_217)) as u64));
t_221 = __nm_cat(t_215, &*{t_220});
t_222 = Big::S(14i64);
t_223 = Big::S(4i64);
t_224 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_222.clone(), Big::S(0i64))) | (((__nm_blt(t_223.clone(), Big::S(0i64))) | (((__nm_blt(t_224.clone(), t_222.clone())) | (__nm_blt(__nm_bsub(t_224.clone(), t_222.clone()), t_223.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_225 = (((__nm_btos(t_222.clone())) as u64)).wrapping_add(((__nm_btos(t_223.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_222.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_225)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_226 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_222)) as u64), ((__nm_btos(t_223)) as u64));
t_227 = __nm_cat(t_221, &*{t_226});
t_228 = Big::S(19i64);
t_229 = Big::S(4i64);
t_230 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_228.clone(), Big::S(0i64))) | (((__nm_blt(t_229.clone(), Big::S(0i64))) | (((__nm_blt(t_230.clone(), t_228.clone())) | (__nm_blt(__nm_bsub(t_230.clone(), t_228.clone()), t_229.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_231 = (((__nm_btos(t_228.clone())) as u64)).wrapping_add(((__nm_btos(t_229.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_228.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_231)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_232 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_228)) as u64), ((__nm_btos(t_229)) as u64));
t_233 = __nm_cat(t_227, &*{t_232});
t_234 = Big::S(24i64);
t_235 = Big::S(12i64);
t_236 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_234.clone(), Big::S(0i64))) | (((__nm_blt(t_235.clone(), Big::S(0i64))) | (((__nm_blt(t_236.clone(), t_234.clone())) | (__nm_blt(__nm_bsub(t_236.clone(), t_234.clone()), t_235.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_237 = (((__nm_btos(t_234.clone())) as u64)).wrapping_add(((__nm_btos(t_235.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_234.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_237)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_238 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_234)) as u64), ((__nm_btos(t_235)) as u64));
t_239 = __nm_cat(t_233, &*{t_238});
t_240 = k_std_str_lower_ascii_e68674d5(t_239);
t_241 = Big::S(8i64);
t_242 = Big::S(4i64);
t_243 = __nm_bofu(((__nm_sblen(&*{t_240.clone()})) as u128));
if (((__nm_blt(t_241.clone(), Big::S(0i64))) | (((__nm_blt(t_242.clone(), Big::S(0i64))) | (((__nm_blt(t_243.clone(), t_241.clone())) | (__nm_blt(__nm_bsub(t_243.clone(), t_241.clone()), t_242.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_244 = (((__nm_btos(t_241.clone())) as u64)).wrapping_add(((__nm_btos(t_242.clone())) as u64));
if ((((((__nm_sbound(&*{t_240.clone()}, ((__nm_btos(t_241.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_240.clone()}, t_244)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_245 = __nm_sslice(&*{t_240}, ((__nm_btos(t_241)) as u64), ((__nm_btos(t_242)) as u64));
t_246 = __nm_cat(t_210, &*{t_245});
t_247 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_248 = __nm_cat(t_246, &*{t_247});
t_249 = Big::S(0i64);
t_250 = Big::S(8i64);
t_251 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_249.clone(), Big::S(0i64))) | (((__nm_blt(t_250.clone(), Big::S(0i64))) | (((__nm_blt(t_251.clone(), t_249.clone())) | (__nm_blt(__nm_bsub(t_251.clone(), t_249.clone()), t_250.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_252 = (((__nm_btos(t_249.clone())) as u64)).wrapping_add(((__nm_btos(t_250.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_249.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_252)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_253 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_249)) as u64), ((__nm_btos(t_250)) as u64));
t_254 = Big::S(9i64);
t_255 = Big::S(4i64);
t_256 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_254.clone(), Big::S(0i64))) | (((__nm_blt(t_255.clone(), Big::S(0i64))) | (((__nm_blt(t_256.clone(), t_254.clone())) | (__nm_blt(__nm_bsub(t_256.clone(), t_254.clone()), t_255.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_257 = (((__nm_btos(t_254.clone())) as u64)).wrapping_add(((__nm_btos(t_255.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_254.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_257)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_258 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_254)) as u64), ((__nm_btos(t_255)) as u64));
t_259 = __nm_cat(t_253, &*{t_258});
t_260 = Big::S(14i64);
t_261 = Big::S(4i64);
t_262 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_260.clone(), Big::S(0i64))) | (((__nm_blt(t_261.clone(), Big::S(0i64))) | (((__nm_blt(t_262.clone(), t_260.clone())) | (__nm_blt(__nm_bsub(t_262.clone(), t_260.clone()), t_261.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_263 = (((__nm_btos(t_260.clone())) as u64)).wrapping_add(((__nm_btos(t_261.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_260.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_263)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_264 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_260)) as u64), ((__nm_btos(t_261)) as u64));
t_265 = __nm_cat(t_259, &*{t_264});
t_266 = Big::S(19i64);
t_267 = Big::S(4i64);
t_268 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_266.clone(), Big::S(0i64))) | (((__nm_blt(t_267.clone(), Big::S(0i64))) | (((__nm_blt(t_268.clone(), t_266.clone())) | (__nm_blt(__nm_bsub(t_268.clone(), t_266.clone()), t_267.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_269 = (((__nm_btos(t_266.clone())) as u64)).wrapping_add(((__nm_btos(t_267.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_266.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_269)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_270 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_266)) as u64), ((__nm_btos(t_267)) as u64));
t_271 = __nm_cat(t_265, &*{t_270});
t_272 = Big::S(24i64);
t_273 = Big::S(12i64);
t_274 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_272.clone(), Big::S(0i64))) | (((__nm_blt(t_273.clone(), Big::S(0i64))) | (((__nm_blt(t_274.clone(), t_272.clone())) | (__nm_blt(__nm_bsub(t_274.clone(), t_272.clone()), t_273.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_275 = (((__nm_btos(t_272.clone())) as u64)).wrapping_add(((__nm_btos(t_273.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_272.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_275)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_276 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_272)) as u64), ((__nm_btos(t_273)) as u64));
t_277 = __nm_cat(t_271, &*{t_276});
t_278 = k_std_str_lower_ascii_e68674d5(t_277);
t_279 = Big::S(12i64);
t_280 = Big::S(4i64);
t_281 = __nm_bofu(((__nm_sblen(&*{t_278.clone()})) as u128));
if (((__nm_blt(t_279.clone(), Big::S(0i64))) | (((__nm_blt(t_280.clone(), Big::S(0i64))) | (((__nm_blt(t_281.clone(), t_279.clone())) | (__nm_blt(__nm_bsub(t_281.clone(), t_279.clone()), t_280.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_282 = (((__nm_btos(t_279.clone())) as u64)).wrapping_add(((__nm_btos(t_280.clone())) as u64));
if ((((((__nm_sbound(&*{t_278.clone()}, ((__nm_btos(t_279.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_278.clone()}, t_282)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_283 = __nm_sslice(&*{t_278}, ((__nm_btos(t_279)) as u64), ((__nm_btos(t_280)) as u64));
t_284 = __nm_cat(t_248, &*{t_283});
t_285 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_286 = __nm_cat(t_284, &*{t_285});
t_287 = Big::S(0i64);
t_288 = Big::S(8i64);
t_289 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_287.clone(), Big::S(0i64))) | (((__nm_blt(t_288.clone(), Big::S(0i64))) | (((__nm_blt(t_289.clone(), t_287.clone())) | (__nm_blt(__nm_bsub(t_289.clone(), t_287.clone()), t_288.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_290 = (((__nm_btos(t_287.clone())) as u64)).wrapping_add(((__nm_btos(t_288.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_287.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_290)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_291 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_287)) as u64), ((__nm_btos(t_288)) as u64));
t_292 = Big::S(9i64);
t_293 = Big::S(4i64);
t_294 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_292.clone(), Big::S(0i64))) | (((__nm_blt(t_293.clone(), Big::S(0i64))) | (((__nm_blt(t_294.clone(), t_292.clone())) | (__nm_blt(__nm_bsub(t_294.clone(), t_292.clone()), t_293.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_295 = (((__nm_btos(t_292.clone())) as u64)).wrapping_add(((__nm_btos(t_293.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_292.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_295)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_296 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_292)) as u64), ((__nm_btos(t_293)) as u64));
t_297 = __nm_cat(t_291, &*{t_296});
t_298 = Big::S(14i64);
t_299 = Big::S(4i64);
t_300 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_298.clone(), Big::S(0i64))) | (((__nm_blt(t_299.clone(), Big::S(0i64))) | (((__nm_blt(t_300.clone(), t_298.clone())) | (__nm_blt(__nm_bsub(t_300.clone(), t_298.clone()), t_299.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_301 = (((__nm_btos(t_298.clone())) as u64)).wrapping_add(((__nm_btos(t_299.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_298.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_301)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_302 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_298)) as u64), ((__nm_btos(t_299)) as u64));
t_303 = __nm_cat(t_297, &*{t_302});
t_304 = Big::S(19i64);
t_305 = Big::S(4i64);
t_306 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_304.clone(), Big::S(0i64))) | (((__nm_blt(t_305.clone(), Big::S(0i64))) | (((__nm_blt(t_306.clone(), t_304.clone())) | (__nm_blt(__nm_bsub(t_306.clone(), t_304.clone()), t_305.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_307 = (((__nm_btos(t_304.clone())) as u64)).wrapping_add(((__nm_btos(t_305.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_304.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_307)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_308 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_304)) as u64), ((__nm_btos(t_305)) as u64));
t_309 = __nm_cat(t_303, &*{t_308});
t_310 = Big::S(24i64);
t_311 = Big::S(12i64);
t_312 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_310.clone(), Big::S(0i64))) | (((__nm_blt(t_311.clone(), Big::S(0i64))) | (((__nm_blt(t_312.clone(), t_310.clone())) | (__nm_blt(__nm_bsub(t_312.clone(), t_310.clone()), t_311.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_313 = (((__nm_btos(t_310.clone())) as u64)).wrapping_add(((__nm_btos(t_311.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_310.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_313)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_314 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_310)) as u64), ((__nm_btos(t_311)) as u64));
t_315 = __nm_cat(t_309, &*{t_314});
t_316 = k_std_str_lower_ascii_e68674d5(t_315);
t_317 = Big::S(16i64);
t_318 = Big::S(4i64);
t_319 = __nm_bofu(((__nm_sblen(&*{t_316.clone()})) as u128));
if (((__nm_blt(t_317.clone(), Big::S(0i64))) | (((__nm_blt(t_318.clone(), Big::S(0i64))) | (((__nm_blt(t_319.clone(), t_317.clone())) | (__nm_blt(__nm_bsub(t_319.clone(), t_317.clone()), t_318.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_320 = (((__nm_btos(t_317.clone())) as u64)).wrapping_add(((__nm_btos(t_318.clone())) as u64));
if ((((((__nm_sbound(&*{t_316.clone()}, ((__nm_btos(t_317.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_316.clone()}, t_320)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_321 = __nm_sslice(&*{t_316}, ((__nm_btos(t_317)) as u64), ((__nm_btos(t_318)) as u64));
t_322 = __nm_cat(t_286, &*{t_321});
t_323 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_324 = __nm_cat(t_322, &*{t_323});
t_325 = Big::S(0i64);
t_326 = Big::S(8i64);
t_327 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_325.clone(), Big::S(0i64))) | (((__nm_blt(t_326.clone(), Big::S(0i64))) | (((__nm_blt(t_327.clone(), t_325.clone())) | (__nm_blt(__nm_bsub(t_327.clone(), t_325.clone()), t_326.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_328 = (((__nm_btos(t_325.clone())) as u64)).wrapping_add(((__nm_btos(t_326.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_325.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_328)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_329 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_325)) as u64), ((__nm_btos(t_326)) as u64));
t_330 = Big::S(9i64);
t_331 = Big::S(4i64);
t_332 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_330.clone(), Big::S(0i64))) | (((__nm_blt(t_331.clone(), Big::S(0i64))) | (((__nm_blt(t_332.clone(), t_330.clone())) | (__nm_blt(__nm_bsub(t_332.clone(), t_330.clone()), t_331.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_333 = (((__nm_btos(t_330.clone())) as u64)).wrapping_add(((__nm_btos(t_331.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_330.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_333)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_334 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_330)) as u64), ((__nm_btos(t_331)) as u64));
t_335 = __nm_cat(t_329, &*{t_334});
t_336 = Big::S(14i64);
t_337 = Big::S(4i64);
t_338 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_336.clone(), Big::S(0i64))) | (((__nm_blt(t_337.clone(), Big::S(0i64))) | (((__nm_blt(t_338.clone(), t_336.clone())) | (__nm_blt(__nm_bsub(t_338.clone(), t_336.clone()), t_337.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_339 = (((__nm_btos(t_336.clone())) as u64)).wrapping_add(((__nm_btos(t_337.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_336.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_339)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_340 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_336)) as u64), ((__nm_btos(t_337)) as u64));
t_341 = __nm_cat(t_335, &*{t_340});
t_342 = Big::S(19i64);
t_343 = Big::S(4i64);
t_344 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_342.clone(), Big::S(0i64))) | (((__nm_blt(t_343.clone(), Big::S(0i64))) | (((__nm_blt(t_344.clone(), t_342.clone())) | (__nm_blt(__nm_bsub(t_344.clone(), t_342.clone()), t_343.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_345 = (((__nm_btos(t_342.clone())) as u64)).wrapping_add(((__nm_btos(t_343.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_342.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_345)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_346 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_342)) as u64), ((__nm_btos(t_343)) as u64));
t_347 = __nm_cat(t_341, &*{t_346});
t_348 = Big::S(24i64);
t_349 = Big::S(12i64);
t_350 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_348.clone(), Big::S(0i64))) | (((__nm_blt(t_349.clone(), Big::S(0i64))) | (((__nm_blt(t_350.clone(), t_348.clone())) | (__nm_blt(__nm_bsub(t_350.clone(), t_348.clone()), t_349.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_351 = (((__nm_btos(t_348.clone())) as u64)).wrapping_add(((__nm_btos(t_349.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_348.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_351)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_352 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_348)) as u64), ((__nm_btos(t_349)) as u64));
t_353 = __nm_cat(t_347, &*{t_352});
t_354 = k_std_str_lower_ascii_e68674d5(t_353);
t_355 = Big::S(20i64);
t_356 = Big::S(12i64);
t_357 = __nm_bofu(((__nm_sblen(&*{t_354.clone()})) as u128));
if (((__nm_blt(t_355.clone(), Big::S(0i64))) | (((__nm_blt(t_356.clone(), Big::S(0i64))) | (((__nm_blt(t_357.clone(), t_355.clone())) | (__nm_blt(__nm_bsub(t_357.clone(), t_355.clone()), t_356.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_358 = (((__nm_btos(t_355.clone())) as u64)).wrapping_add(((__nm_btos(t_356.clone())) as u64));
if ((((((__nm_sbound(&*{t_354.clone()}, ((__nm_btos(t_355.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_354.clone()}, t_358)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_359 = __nm_sslice(&*{t_354}, ((__nm_btos(t_355)) as u64), ((__nm_btos(t_356)) as u64));
t_360 = __nm_cat(t_324, &*{t_359});
r_361 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_360)) };
} else {
r_361 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
r_362 = r_361;
} else {
r_362 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
r_1276 = r_362;
} else {
t_363 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
t_364 = Big::S(38i64);
t_365 = __nm_beq(t_363, t_364);
if (t_365) != 0 {
t_366 = Big::S(0i64);
t_367 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_366.clone(), Big::S(0i64))) | (__nm_ble(t_367, t_366.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_368 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_366)) as u64));
t_369 = __nm_bofu(((t_368) as u128));
t_370 = Big::S(123i64);
t_371 = __nm_beq(t_369, t_370);
t_372 = Big::S(37i64);
t_373 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_372.clone(), Big::S(0i64))) | (__nm_ble(t_373, t_372.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_374 = __nm_sbat(&*{t_11.clone()}, ((__nm_btos(t_372)) as u64));
t_375 = __nm_bofu(((t_374) as u128));
t_376 = Big::S(125i64);
t_377 = __nm_beq(t_375, t_376);
t_378 = ((t_371) & (t_377));
if (t_378) != 0 {
t_379 = Big::S(1i64);
t_380 = Big::S(36i64);
t_381 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_379.clone(), Big::S(0i64))) | (((__nm_blt(t_380.clone(), Big::S(0i64))) | (((__nm_blt(t_381.clone(), t_379.clone())) | (__nm_blt(__nm_bsub(t_381.clone(), t_379.clone()), t_380.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_382 = (((__nm_btos(t_379.clone())) as u64)).wrapping_add(((__nm_btos(t_380.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_379.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_382)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_383 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_379)) as u64), ((__nm_btos(t_380)) as u64));
t_384 = Big::S(8i64);
t_385 = __nm_bofu(((__nm_sblen(&*{t_383.clone()})) as u128));
if (((__nm_blt(t_384.clone(), Big::S(0i64))) | (__nm_ble(t_385, t_384.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_386 = __nm_sbat(&*{t_383}, ((__nm_btos(t_384)) as u64));
t_387 = __nm_bofu(((t_386) as u128));
t_388 = Big::S(45i64);
t_389 = __nm_beq(t_387, t_388);
t_390 = Big::S(1i64);
t_391 = Big::S(36i64);
t_392 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_390.clone(), Big::S(0i64))) | (((__nm_blt(t_391.clone(), Big::S(0i64))) | (((__nm_blt(t_392.clone(), t_390.clone())) | (__nm_blt(__nm_bsub(t_392.clone(), t_390.clone()), t_391.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_393 = (((__nm_btos(t_390.clone())) as u64)).wrapping_add(((__nm_btos(t_391.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_390.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_393)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_394 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_390)) as u64), ((__nm_btos(t_391)) as u64));
t_395 = Big::S(13i64);
t_396 = __nm_bofu(((__nm_sblen(&*{t_394.clone()})) as u128));
if (((__nm_blt(t_395.clone(), Big::S(0i64))) | (__nm_ble(t_396, t_395.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_397 = __nm_sbat(&*{t_394}, ((__nm_btos(t_395)) as u64));
t_398 = __nm_bofu(((t_397) as u128));
t_399 = Big::S(45i64);
t_400 = __nm_beq(t_398, t_399);
t_401 = ((t_389) & (t_400));
t_402 = Big::S(1i64);
t_403 = Big::S(36i64);
t_404 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_402.clone(), Big::S(0i64))) | (((__nm_blt(t_403.clone(), Big::S(0i64))) | (((__nm_blt(t_404.clone(), t_402.clone())) | (__nm_blt(__nm_bsub(t_404.clone(), t_402.clone()), t_403.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_405 = (((__nm_btos(t_402.clone())) as u64)).wrapping_add(((__nm_btos(t_403.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_402.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_405)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_406 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_402)) as u64), ((__nm_btos(t_403)) as u64));
t_407 = Big::S(18i64);
t_408 = __nm_bofu(((__nm_sblen(&*{t_406.clone()})) as u128));
if (((__nm_blt(t_407.clone(), Big::S(0i64))) | (__nm_ble(t_408, t_407.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_409 = __nm_sbat(&*{t_406}, ((__nm_btos(t_407)) as u64));
t_410 = __nm_bofu(((t_409) as u128));
t_411 = Big::S(45i64);
t_412 = __nm_beq(t_410, t_411);
t_413 = ((t_401) & (t_412));
t_414 = Big::S(1i64);
t_415 = Big::S(36i64);
t_416 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_414.clone(), Big::S(0i64))) | (((__nm_blt(t_415.clone(), Big::S(0i64))) | (((__nm_blt(t_416.clone(), t_414.clone())) | (__nm_blt(__nm_bsub(t_416.clone(), t_414.clone()), t_415.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_417 = (((__nm_btos(t_414.clone())) as u64)).wrapping_add(((__nm_btos(t_415.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_414.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_417)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_418 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_414)) as u64), ((__nm_btos(t_415)) as u64));
t_419 = Big::S(23i64);
t_420 = __nm_bofu(((__nm_sblen(&*{t_418.clone()})) as u128));
if (((__nm_blt(t_419.clone(), Big::S(0i64))) | (__nm_ble(t_420, t_419.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_421 = __nm_sbat(&*{t_418}, ((__nm_btos(t_419)) as u64));
t_422 = __nm_bofu(((t_421) as u128));
t_423 = Big::S(45i64);
t_424 = __nm_beq(t_422, t_423);
t_425 = ((t_413) & (t_424));
if (t_425) != 0 {
t_449 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_426(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_450 = Big::S(1i64);
t_451 = Big::S(36i64);
t_452 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_450.clone(), Big::S(0i64))) | (((__nm_blt(t_451.clone(), Big::S(0i64))) | (((__nm_blt(t_452.clone(), t_450.clone())) | (__nm_blt(__nm_bsub(t_452.clone(), t_450.clone()), t_451.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_453 = (((__nm_btos(t_450.clone())) as u64)).wrapping_add(((__nm_btos(t_451.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_450.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_453)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_454 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_450)) as u64), ((__nm_btos(t_451)) as u64));
t_455 = Big::S(0i64);
t_456 = Big::S(8i64);
t_457 = __nm_bofu(((__nm_sblen(&*{t_454.clone()})) as u128));
if (((__nm_blt(t_455.clone(), Big::S(0i64))) | (((__nm_blt(t_456.clone(), Big::S(0i64))) | (((__nm_blt(t_457.clone(), t_455.clone())) | (__nm_blt(__nm_bsub(t_457.clone(), t_455.clone()), t_456.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_458 = (((__nm_btos(t_455.clone())) as u64)).wrapping_add(((__nm_btos(t_456.clone())) as u64));
if ((((((__nm_sbound(&*{t_454.clone()}, ((__nm_btos(t_455.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_454.clone()}, t_458)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_459 = __nm_sslice(&*{t_454}, ((__nm_btos(t_455)) as u64), ((__nm_btos(t_456)) as u64));
t_460 = Big::S(1i64);
t_461 = Big::S(36i64);
t_462 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_460.clone(), Big::S(0i64))) | (((__nm_blt(t_461.clone(), Big::S(0i64))) | (((__nm_blt(t_462.clone(), t_460.clone())) | (__nm_blt(__nm_bsub(t_462.clone(), t_460.clone()), t_461.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_463 = (((__nm_btos(t_460.clone())) as u64)).wrapping_add(((__nm_btos(t_461.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_460.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_463)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_464 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_460)) as u64), ((__nm_btos(t_461)) as u64));
t_465 = Big::S(9i64);
t_466 = Big::S(4i64);
t_467 = __nm_bofu(((__nm_sblen(&*{t_464.clone()})) as u128));
if (((__nm_blt(t_465.clone(), Big::S(0i64))) | (((__nm_blt(t_466.clone(), Big::S(0i64))) | (((__nm_blt(t_467.clone(), t_465.clone())) | (__nm_blt(__nm_bsub(t_467.clone(), t_465.clone()), t_466.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_468 = (((__nm_btos(t_465.clone())) as u64)).wrapping_add(((__nm_btos(t_466.clone())) as u64));
if ((((((__nm_sbound(&*{t_464.clone()}, ((__nm_btos(t_465.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_464.clone()}, t_468)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_469 = __nm_sslice(&*{t_464}, ((__nm_btos(t_465)) as u64), ((__nm_btos(t_466)) as u64));
t_470 = __nm_cat(t_459, &*{t_469});
t_471 = Big::S(1i64);
t_472 = Big::S(36i64);
t_473 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_471.clone(), Big::S(0i64))) | (((__nm_blt(t_472.clone(), Big::S(0i64))) | (((__nm_blt(t_473.clone(), t_471.clone())) | (__nm_blt(__nm_bsub(t_473.clone(), t_471.clone()), t_472.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_474 = (((__nm_btos(t_471.clone())) as u64)).wrapping_add(((__nm_btos(t_472.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_471.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_474)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_475 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_471)) as u64), ((__nm_btos(t_472)) as u64));
t_476 = Big::S(14i64);
t_477 = Big::S(4i64);
t_478 = __nm_bofu(((__nm_sblen(&*{t_475.clone()})) as u128));
if (((__nm_blt(t_476.clone(), Big::S(0i64))) | (((__nm_blt(t_477.clone(), Big::S(0i64))) | (((__nm_blt(t_478.clone(), t_476.clone())) | (__nm_blt(__nm_bsub(t_478.clone(), t_476.clone()), t_477.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_479 = (((__nm_btos(t_476.clone())) as u64)).wrapping_add(((__nm_btos(t_477.clone())) as u64));
if ((((((__nm_sbound(&*{t_475.clone()}, ((__nm_btos(t_476.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_475.clone()}, t_479)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_480 = __nm_sslice(&*{t_475}, ((__nm_btos(t_476)) as u64), ((__nm_btos(t_477)) as u64));
t_481 = __nm_cat(t_470, &*{t_480});
t_482 = Big::S(1i64);
t_483 = Big::S(36i64);
t_484 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_482.clone(), Big::S(0i64))) | (((__nm_blt(t_483.clone(), Big::S(0i64))) | (((__nm_blt(t_484.clone(), t_482.clone())) | (__nm_blt(__nm_bsub(t_484.clone(), t_482.clone()), t_483.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_485 = (((__nm_btos(t_482.clone())) as u64)).wrapping_add(((__nm_btos(t_483.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_482.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_485)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_486 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_482)) as u64), ((__nm_btos(t_483)) as u64));
t_487 = Big::S(19i64);
t_488 = Big::S(4i64);
t_489 = __nm_bofu(((__nm_sblen(&*{t_486.clone()})) as u128));
if (((__nm_blt(t_487.clone(), Big::S(0i64))) | (((__nm_blt(t_488.clone(), Big::S(0i64))) | (((__nm_blt(t_489.clone(), t_487.clone())) | (__nm_blt(__nm_bsub(t_489.clone(), t_487.clone()), t_488.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_490 = (((__nm_btos(t_487.clone())) as u64)).wrapping_add(((__nm_btos(t_488.clone())) as u64));
if ((((((__nm_sbound(&*{t_486.clone()}, ((__nm_btos(t_487.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_486.clone()}, t_490)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_491 = __nm_sslice(&*{t_486}, ((__nm_btos(t_487)) as u64), ((__nm_btos(t_488)) as u64));
t_492 = __nm_cat(t_481, &*{t_491});
t_493 = Big::S(1i64);
t_494 = Big::S(36i64);
t_495 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_493.clone(), Big::S(0i64))) | (((__nm_blt(t_494.clone(), Big::S(0i64))) | (((__nm_blt(t_495.clone(), t_493.clone())) | (__nm_blt(__nm_bsub(t_495.clone(), t_493.clone()), t_494.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_496 = (((__nm_btos(t_493.clone())) as u64)).wrapping_add(((__nm_btos(t_494.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_493.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_496)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_497 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_493)) as u64), ((__nm_btos(t_494)) as u64));
t_498 = Big::S(24i64);
t_499 = Big::S(12i64);
t_500 = __nm_bofu(((__nm_sblen(&*{t_497.clone()})) as u128));
if (((__nm_blt(t_498.clone(), Big::S(0i64))) | (((__nm_blt(t_499.clone(), Big::S(0i64))) | (((__nm_blt(t_500.clone(), t_498.clone())) | (__nm_blt(__nm_bsub(t_500.clone(), t_498.clone()), t_499.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_501 = (((__nm_btos(t_498.clone())) as u64)).wrapping_add(((__nm_btos(t_499.clone())) as u64));
if ((((((__nm_sbound(&*{t_497.clone()}, ((__nm_btos(t_498.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_497.clone()}, t_501)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_502 = __nm_sslice(&*{t_497}, ((__nm_btos(t_498)) as u64), ((__nm_btos(t_499)) as u64));
t_503 = __nm_cat(t_492, &*{t_502});
t_504 = k_std_str_bytes_33c0a508(t_503);
t_505 = k_std_array_all_2c953a97_u(t_449, t_504);
if (t_505) != 0 {
t_506 = Big::S(1i64);
t_507 = Big::S(36i64);
t_508 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_506.clone(), Big::S(0i64))) | (((__nm_blt(t_507.clone(), Big::S(0i64))) | (((__nm_blt(t_508.clone(), t_506.clone())) | (__nm_blt(__nm_bsub(t_508.clone(), t_506.clone()), t_507.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_509 = (((__nm_btos(t_506.clone())) as u64)).wrapping_add(((__nm_btos(t_507.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_506.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_509)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_510 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_506)) as u64), ((__nm_btos(t_507)) as u64));
t_511 = Big::S(0i64);
t_512 = Big::S(8i64);
t_513 = __nm_bofu(((__nm_sblen(&*{t_510.clone()})) as u128));
if (((__nm_blt(t_511.clone(), Big::S(0i64))) | (((__nm_blt(t_512.clone(), Big::S(0i64))) | (((__nm_blt(t_513.clone(), t_511.clone())) | (__nm_blt(__nm_bsub(t_513.clone(), t_511.clone()), t_512.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_514 = (((__nm_btos(t_511.clone())) as u64)).wrapping_add(((__nm_btos(t_512.clone())) as u64));
if ((((((__nm_sbound(&*{t_510.clone()}, ((__nm_btos(t_511.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_510.clone()}, t_514)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_515 = __nm_sslice(&*{t_510}, ((__nm_btos(t_511)) as u64), ((__nm_btos(t_512)) as u64));
t_516 = Big::S(1i64);
t_517 = Big::S(36i64);
t_518 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_516.clone(), Big::S(0i64))) | (((__nm_blt(t_517.clone(), Big::S(0i64))) | (((__nm_blt(t_518.clone(), t_516.clone())) | (__nm_blt(__nm_bsub(t_518.clone(), t_516.clone()), t_517.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_519 = (((__nm_btos(t_516.clone())) as u64)).wrapping_add(((__nm_btos(t_517.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_516.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_519)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_520 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_516)) as u64), ((__nm_btos(t_517)) as u64));
t_521 = Big::S(9i64);
t_522 = Big::S(4i64);
t_523 = __nm_bofu(((__nm_sblen(&*{t_520.clone()})) as u128));
if (((__nm_blt(t_521.clone(), Big::S(0i64))) | (((__nm_blt(t_522.clone(), Big::S(0i64))) | (((__nm_blt(t_523.clone(), t_521.clone())) | (__nm_blt(__nm_bsub(t_523.clone(), t_521.clone()), t_522.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_524 = (((__nm_btos(t_521.clone())) as u64)).wrapping_add(((__nm_btos(t_522.clone())) as u64));
if ((((((__nm_sbound(&*{t_520.clone()}, ((__nm_btos(t_521.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_520.clone()}, t_524)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_525 = __nm_sslice(&*{t_520}, ((__nm_btos(t_521)) as u64), ((__nm_btos(t_522)) as u64));
t_526 = __nm_cat(t_515, &*{t_525});
t_527 = Big::S(1i64);
t_528 = Big::S(36i64);
t_529 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_527.clone(), Big::S(0i64))) | (((__nm_blt(t_528.clone(), Big::S(0i64))) | (((__nm_blt(t_529.clone(), t_527.clone())) | (__nm_blt(__nm_bsub(t_529.clone(), t_527.clone()), t_528.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_530 = (((__nm_btos(t_527.clone())) as u64)).wrapping_add(((__nm_btos(t_528.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_527.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_530)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_531 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_527)) as u64), ((__nm_btos(t_528)) as u64));
t_532 = Big::S(14i64);
t_533 = Big::S(4i64);
t_534 = __nm_bofu(((__nm_sblen(&*{t_531.clone()})) as u128));
if (((__nm_blt(t_532.clone(), Big::S(0i64))) | (((__nm_blt(t_533.clone(), Big::S(0i64))) | (((__nm_blt(t_534.clone(), t_532.clone())) | (__nm_blt(__nm_bsub(t_534.clone(), t_532.clone()), t_533.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_535 = (((__nm_btos(t_532.clone())) as u64)).wrapping_add(((__nm_btos(t_533.clone())) as u64));
if ((((((__nm_sbound(&*{t_531.clone()}, ((__nm_btos(t_532.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_531.clone()}, t_535)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_536 = __nm_sslice(&*{t_531}, ((__nm_btos(t_532)) as u64), ((__nm_btos(t_533)) as u64));
t_537 = __nm_cat(t_526, &*{t_536});
t_538 = Big::S(1i64);
t_539 = Big::S(36i64);
t_540 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_538.clone(), Big::S(0i64))) | (((__nm_blt(t_539.clone(), Big::S(0i64))) | (((__nm_blt(t_540.clone(), t_538.clone())) | (__nm_blt(__nm_bsub(t_540.clone(), t_538.clone()), t_539.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_541 = (((__nm_btos(t_538.clone())) as u64)).wrapping_add(((__nm_btos(t_539.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_538.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_541)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_542 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_538)) as u64), ((__nm_btos(t_539)) as u64));
t_543 = Big::S(19i64);
t_544 = Big::S(4i64);
t_545 = __nm_bofu(((__nm_sblen(&*{t_542.clone()})) as u128));
if (((__nm_blt(t_543.clone(), Big::S(0i64))) | (((__nm_blt(t_544.clone(), Big::S(0i64))) | (((__nm_blt(t_545.clone(), t_543.clone())) | (__nm_blt(__nm_bsub(t_545.clone(), t_543.clone()), t_544.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_546 = (((__nm_btos(t_543.clone())) as u64)).wrapping_add(((__nm_btos(t_544.clone())) as u64));
if ((((((__nm_sbound(&*{t_542.clone()}, ((__nm_btos(t_543.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_542.clone()}, t_546)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_547 = __nm_sslice(&*{t_542}, ((__nm_btos(t_543)) as u64), ((__nm_btos(t_544)) as u64));
t_548 = __nm_cat(t_537, &*{t_547});
t_549 = Big::S(1i64);
t_550 = Big::S(36i64);
t_551 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_549.clone(), Big::S(0i64))) | (((__nm_blt(t_550.clone(), Big::S(0i64))) | (((__nm_blt(t_551.clone(), t_549.clone())) | (__nm_blt(__nm_bsub(t_551.clone(), t_549.clone()), t_550.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_552 = (((__nm_btos(t_549.clone())) as u64)).wrapping_add(((__nm_btos(t_550.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_549.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_552)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_553 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_549)) as u64), ((__nm_btos(t_550)) as u64));
t_554 = Big::S(24i64);
t_555 = Big::S(12i64);
t_556 = __nm_bofu(((__nm_sblen(&*{t_553.clone()})) as u128));
if (((__nm_blt(t_554.clone(), Big::S(0i64))) | (((__nm_blt(t_555.clone(), Big::S(0i64))) | (((__nm_blt(t_556.clone(), t_554.clone())) | (__nm_blt(__nm_bsub(t_556.clone(), t_554.clone()), t_555.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_557 = (((__nm_btos(t_554.clone())) as u64)).wrapping_add(((__nm_btos(t_555.clone())) as u64));
if ((((((__nm_sbound(&*{t_553.clone()}, ((__nm_btos(t_554.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_553.clone()}, t_557)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_558 = __nm_sslice(&*{t_553}, ((__nm_btos(t_554)) as u64), ((__nm_btos(t_555)) as u64));
t_559 = __nm_cat(t_548, &*{t_558});
t_560 = k_std_str_lower_ascii_e68674d5(t_559);
t_561 = Big::S(0i64);
t_562 = Big::S(8i64);
t_563 = __nm_bofu(((__nm_sblen(&*{t_560.clone()})) as u128));
if (((__nm_blt(t_561.clone(), Big::S(0i64))) | (((__nm_blt(t_562.clone(), Big::S(0i64))) | (((__nm_blt(t_563.clone(), t_561.clone())) | (__nm_blt(__nm_bsub(t_563.clone(), t_561.clone()), t_562.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_564 = (((__nm_btos(t_561.clone())) as u64)).wrapping_add(((__nm_btos(t_562.clone())) as u64));
if ((((((__nm_sbound(&*{t_560.clone()}, ((__nm_btos(t_561.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_560.clone()}, t_564)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_565 = __nm_sslice(&*{t_560}, ((__nm_btos(t_561)) as u64), ((__nm_btos(t_562)) as u64));
t_566 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_567 = __nm_cat(t_565, &*{t_566});
t_568 = Big::S(1i64);
t_569 = Big::S(36i64);
t_570 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_568.clone(), Big::S(0i64))) | (((__nm_blt(t_569.clone(), Big::S(0i64))) | (((__nm_blt(t_570.clone(), t_568.clone())) | (__nm_blt(__nm_bsub(t_570.clone(), t_568.clone()), t_569.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_571 = (((__nm_btos(t_568.clone())) as u64)).wrapping_add(((__nm_btos(t_569.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_568.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_571)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_572 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_568)) as u64), ((__nm_btos(t_569)) as u64));
t_573 = Big::S(0i64);
t_574 = Big::S(8i64);
t_575 = __nm_bofu(((__nm_sblen(&*{t_572.clone()})) as u128));
if (((__nm_blt(t_573.clone(), Big::S(0i64))) | (((__nm_blt(t_574.clone(), Big::S(0i64))) | (((__nm_blt(t_575.clone(), t_573.clone())) | (__nm_blt(__nm_bsub(t_575.clone(), t_573.clone()), t_574.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_576 = (((__nm_btos(t_573.clone())) as u64)).wrapping_add(((__nm_btos(t_574.clone())) as u64));
if ((((((__nm_sbound(&*{t_572.clone()}, ((__nm_btos(t_573.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_572.clone()}, t_576)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_577 = __nm_sslice(&*{t_572}, ((__nm_btos(t_573)) as u64), ((__nm_btos(t_574)) as u64));
t_578 = Big::S(1i64);
t_579 = Big::S(36i64);
t_580 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_578.clone(), Big::S(0i64))) | (((__nm_blt(t_579.clone(), Big::S(0i64))) | (((__nm_blt(t_580.clone(), t_578.clone())) | (__nm_blt(__nm_bsub(t_580.clone(), t_578.clone()), t_579.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_581 = (((__nm_btos(t_578.clone())) as u64)).wrapping_add(((__nm_btos(t_579.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_578.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_581)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_582 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_578)) as u64), ((__nm_btos(t_579)) as u64));
t_583 = Big::S(9i64);
t_584 = Big::S(4i64);
t_585 = __nm_bofu(((__nm_sblen(&*{t_582.clone()})) as u128));
if (((__nm_blt(t_583.clone(), Big::S(0i64))) | (((__nm_blt(t_584.clone(), Big::S(0i64))) | (((__nm_blt(t_585.clone(), t_583.clone())) | (__nm_blt(__nm_bsub(t_585.clone(), t_583.clone()), t_584.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_586 = (((__nm_btos(t_583.clone())) as u64)).wrapping_add(((__nm_btos(t_584.clone())) as u64));
if ((((((__nm_sbound(&*{t_582.clone()}, ((__nm_btos(t_583.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_582.clone()}, t_586)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_587 = __nm_sslice(&*{t_582}, ((__nm_btos(t_583)) as u64), ((__nm_btos(t_584)) as u64));
t_588 = __nm_cat(t_577, &*{t_587});
t_589 = Big::S(1i64);
t_590 = Big::S(36i64);
t_591 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_589.clone(), Big::S(0i64))) | (((__nm_blt(t_590.clone(), Big::S(0i64))) | (((__nm_blt(t_591.clone(), t_589.clone())) | (__nm_blt(__nm_bsub(t_591.clone(), t_589.clone()), t_590.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_592 = (((__nm_btos(t_589.clone())) as u64)).wrapping_add(((__nm_btos(t_590.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_589.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_592)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_593 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_589)) as u64), ((__nm_btos(t_590)) as u64));
t_594 = Big::S(14i64);
t_595 = Big::S(4i64);
t_596 = __nm_bofu(((__nm_sblen(&*{t_593.clone()})) as u128));
if (((__nm_blt(t_594.clone(), Big::S(0i64))) | (((__nm_blt(t_595.clone(), Big::S(0i64))) | (((__nm_blt(t_596.clone(), t_594.clone())) | (__nm_blt(__nm_bsub(t_596.clone(), t_594.clone()), t_595.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_597 = (((__nm_btos(t_594.clone())) as u64)).wrapping_add(((__nm_btos(t_595.clone())) as u64));
if ((((((__nm_sbound(&*{t_593.clone()}, ((__nm_btos(t_594.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_593.clone()}, t_597)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_598 = __nm_sslice(&*{t_593}, ((__nm_btos(t_594)) as u64), ((__nm_btos(t_595)) as u64));
t_599 = __nm_cat(t_588, &*{t_598});
t_600 = Big::S(1i64);
t_601 = Big::S(36i64);
t_602 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_600.clone(), Big::S(0i64))) | (((__nm_blt(t_601.clone(), Big::S(0i64))) | (((__nm_blt(t_602.clone(), t_600.clone())) | (__nm_blt(__nm_bsub(t_602.clone(), t_600.clone()), t_601.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_603 = (((__nm_btos(t_600.clone())) as u64)).wrapping_add(((__nm_btos(t_601.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_600.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_603)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_604 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_600)) as u64), ((__nm_btos(t_601)) as u64));
t_605 = Big::S(19i64);
t_606 = Big::S(4i64);
t_607 = __nm_bofu(((__nm_sblen(&*{t_604.clone()})) as u128));
if (((__nm_blt(t_605.clone(), Big::S(0i64))) | (((__nm_blt(t_606.clone(), Big::S(0i64))) | (((__nm_blt(t_607.clone(), t_605.clone())) | (__nm_blt(__nm_bsub(t_607.clone(), t_605.clone()), t_606.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_608 = (((__nm_btos(t_605.clone())) as u64)).wrapping_add(((__nm_btos(t_606.clone())) as u64));
if ((((((__nm_sbound(&*{t_604.clone()}, ((__nm_btos(t_605.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_604.clone()}, t_608)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_609 = __nm_sslice(&*{t_604}, ((__nm_btos(t_605)) as u64), ((__nm_btos(t_606)) as u64));
t_610 = __nm_cat(t_599, &*{t_609});
t_611 = Big::S(1i64);
t_612 = Big::S(36i64);
t_613 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_611.clone(), Big::S(0i64))) | (((__nm_blt(t_612.clone(), Big::S(0i64))) | (((__nm_blt(t_613.clone(), t_611.clone())) | (__nm_blt(__nm_bsub(t_613.clone(), t_611.clone()), t_612.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_614 = (((__nm_btos(t_611.clone())) as u64)).wrapping_add(((__nm_btos(t_612.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_611.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_614)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_615 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_611)) as u64), ((__nm_btos(t_612)) as u64));
t_616 = Big::S(24i64);
t_617 = Big::S(12i64);
t_618 = __nm_bofu(((__nm_sblen(&*{t_615.clone()})) as u128));
if (((__nm_blt(t_616.clone(), Big::S(0i64))) | (((__nm_blt(t_617.clone(), Big::S(0i64))) | (((__nm_blt(t_618.clone(), t_616.clone())) | (__nm_blt(__nm_bsub(t_618.clone(), t_616.clone()), t_617.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_619 = (((__nm_btos(t_616.clone())) as u64)).wrapping_add(((__nm_btos(t_617.clone())) as u64));
if ((((((__nm_sbound(&*{t_615.clone()}, ((__nm_btos(t_616.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_615.clone()}, t_619)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_620 = __nm_sslice(&*{t_615}, ((__nm_btos(t_616)) as u64), ((__nm_btos(t_617)) as u64));
t_621 = __nm_cat(t_610, &*{t_620});
t_622 = k_std_str_lower_ascii_e68674d5(t_621);
t_623 = Big::S(8i64);
t_624 = Big::S(4i64);
t_625 = __nm_bofu(((__nm_sblen(&*{t_622.clone()})) as u128));
if (((__nm_blt(t_623.clone(), Big::S(0i64))) | (((__nm_blt(t_624.clone(), Big::S(0i64))) | (((__nm_blt(t_625.clone(), t_623.clone())) | (__nm_blt(__nm_bsub(t_625.clone(), t_623.clone()), t_624.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_626 = (((__nm_btos(t_623.clone())) as u64)).wrapping_add(((__nm_btos(t_624.clone())) as u64));
if ((((((__nm_sbound(&*{t_622.clone()}, ((__nm_btos(t_623.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_622.clone()}, t_626)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_627 = __nm_sslice(&*{t_622}, ((__nm_btos(t_623)) as u64), ((__nm_btos(t_624)) as u64));
t_628 = __nm_cat(t_567, &*{t_627});
t_629 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_630 = __nm_cat(t_628, &*{t_629});
t_631 = Big::S(1i64);
t_632 = Big::S(36i64);
t_633 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_631.clone(), Big::S(0i64))) | (((__nm_blt(t_632.clone(), Big::S(0i64))) | (((__nm_blt(t_633.clone(), t_631.clone())) | (__nm_blt(__nm_bsub(t_633.clone(), t_631.clone()), t_632.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_634 = (((__nm_btos(t_631.clone())) as u64)).wrapping_add(((__nm_btos(t_632.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_631.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_634)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_635 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_631)) as u64), ((__nm_btos(t_632)) as u64));
t_636 = Big::S(0i64);
t_637 = Big::S(8i64);
t_638 = __nm_bofu(((__nm_sblen(&*{t_635.clone()})) as u128));
if (((__nm_blt(t_636.clone(), Big::S(0i64))) | (((__nm_blt(t_637.clone(), Big::S(0i64))) | (((__nm_blt(t_638.clone(), t_636.clone())) | (__nm_blt(__nm_bsub(t_638.clone(), t_636.clone()), t_637.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_639 = (((__nm_btos(t_636.clone())) as u64)).wrapping_add(((__nm_btos(t_637.clone())) as u64));
if ((((((__nm_sbound(&*{t_635.clone()}, ((__nm_btos(t_636.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_635.clone()}, t_639)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_640 = __nm_sslice(&*{t_635}, ((__nm_btos(t_636)) as u64), ((__nm_btos(t_637)) as u64));
t_641 = Big::S(1i64);
t_642 = Big::S(36i64);
t_643 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_641.clone(), Big::S(0i64))) | (((__nm_blt(t_642.clone(), Big::S(0i64))) | (((__nm_blt(t_643.clone(), t_641.clone())) | (__nm_blt(__nm_bsub(t_643.clone(), t_641.clone()), t_642.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_644 = (((__nm_btos(t_641.clone())) as u64)).wrapping_add(((__nm_btos(t_642.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_641.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_644)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_645 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_641)) as u64), ((__nm_btos(t_642)) as u64));
t_646 = Big::S(9i64);
t_647 = Big::S(4i64);
t_648 = __nm_bofu(((__nm_sblen(&*{t_645.clone()})) as u128));
if (((__nm_blt(t_646.clone(), Big::S(0i64))) | (((__nm_blt(t_647.clone(), Big::S(0i64))) | (((__nm_blt(t_648.clone(), t_646.clone())) | (__nm_blt(__nm_bsub(t_648.clone(), t_646.clone()), t_647.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_649 = (((__nm_btos(t_646.clone())) as u64)).wrapping_add(((__nm_btos(t_647.clone())) as u64));
if ((((((__nm_sbound(&*{t_645.clone()}, ((__nm_btos(t_646.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_645.clone()}, t_649)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_650 = __nm_sslice(&*{t_645}, ((__nm_btos(t_646)) as u64), ((__nm_btos(t_647)) as u64));
t_651 = __nm_cat(t_640, &*{t_650});
t_652 = Big::S(1i64);
t_653 = Big::S(36i64);
t_654 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_652.clone(), Big::S(0i64))) | (((__nm_blt(t_653.clone(), Big::S(0i64))) | (((__nm_blt(t_654.clone(), t_652.clone())) | (__nm_blt(__nm_bsub(t_654.clone(), t_652.clone()), t_653.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_655 = (((__nm_btos(t_652.clone())) as u64)).wrapping_add(((__nm_btos(t_653.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_652.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_655)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_656 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_652)) as u64), ((__nm_btos(t_653)) as u64));
t_657 = Big::S(14i64);
t_658 = Big::S(4i64);
t_659 = __nm_bofu(((__nm_sblen(&*{t_656.clone()})) as u128));
if (((__nm_blt(t_657.clone(), Big::S(0i64))) | (((__nm_blt(t_658.clone(), Big::S(0i64))) | (((__nm_blt(t_659.clone(), t_657.clone())) | (__nm_blt(__nm_bsub(t_659.clone(), t_657.clone()), t_658.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_660 = (((__nm_btos(t_657.clone())) as u64)).wrapping_add(((__nm_btos(t_658.clone())) as u64));
if ((((((__nm_sbound(&*{t_656.clone()}, ((__nm_btos(t_657.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_656.clone()}, t_660)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_661 = __nm_sslice(&*{t_656}, ((__nm_btos(t_657)) as u64), ((__nm_btos(t_658)) as u64));
t_662 = __nm_cat(t_651, &*{t_661});
t_663 = Big::S(1i64);
t_664 = Big::S(36i64);
t_665 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_663.clone(), Big::S(0i64))) | (((__nm_blt(t_664.clone(), Big::S(0i64))) | (((__nm_blt(t_665.clone(), t_663.clone())) | (__nm_blt(__nm_bsub(t_665.clone(), t_663.clone()), t_664.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_666 = (((__nm_btos(t_663.clone())) as u64)).wrapping_add(((__nm_btos(t_664.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_663.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_666)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_667 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_663)) as u64), ((__nm_btos(t_664)) as u64));
t_668 = Big::S(19i64);
t_669 = Big::S(4i64);
t_670 = __nm_bofu(((__nm_sblen(&*{t_667.clone()})) as u128));
if (((__nm_blt(t_668.clone(), Big::S(0i64))) | (((__nm_blt(t_669.clone(), Big::S(0i64))) | (((__nm_blt(t_670.clone(), t_668.clone())) | (__nm_blt(__nm_bsub(t_670.clone(), t_668.clone()), t_669.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_671 = (((__nm_btos(t_668.clone())) as u64)).wrapping_add(((__nm_btos(t_669.clone())) as u64));
if ((((((__nm_sbound(&*{t_667.clone()}, ((__nm_btos(t_668.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_667.clone()}, t_671)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_672 = __nm_sslice(&*{t_667}, ((__nm_btos(t_668)) as u64), ((__nm_btos(t_669)) as u64));
t_673 = __nm_cat(t_662, &*{t_672});
t_674 = Big::S(1i64);
t_675 = Big::S(36i64);
t_676 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_674.clone(), Big::S(0i64))) | (((__nm_blt(t_675.clone(), Big::S(0i64))) | (((__nm_blt(t_676.clone(), t_674.clone())) | (__nm_blt(__nm_bsub(t_676.clone(), t_674.clone()), t_675.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_677 = (((__nm_btos(t_674.clone())) as u64)).wrapping_add(((__nm_btos(t_675.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_674.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_677)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_678 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_674)) as u64), ((__nm_btos(t_675)) as u64));
t_679 = Big::S(24i64);
t_680 = Big::S(12i64);
t_681 = __nm_bofu(((__nm_sblen(&*{t_678.clone()})) as u128));
if (((__nm_blt(t_679.clone(), Big::S(0i64))) | (((__nm_blt(t_680.clone(), Big::S(0i64))) | (((__nm_blt(t_681.clone(), t_679.clone())) | (__nm_blt(__nm_bsub(t_681.clone(), t_679.clone()), t_680.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_682 = (((__nm_btos(t_679.clone())) as u64)).wrapping_add(((__nm_btos(t_680.clone())) as u64));
if ((((((__nm_sbound(&*{t_678.clone()}, ((__nm_btos(t_679.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_678.clone()}, t_682)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_683 = __nm_sslice(&*{t_678}, ((__nm_btos(t_679)) as u64), ((__nm_btos(t_680)) as u64));
t_684 = __nm_cat(t_673, &*{t_683});
t_685 = k_std_str_lower_ascii_e68674d5(t_684);
t_686 = Big::S(12i64);
t_687 = Big::S(4i64);
t_688 = __nm_bofu(((__nm_sblen(&*{t_685.clone()})) as u128));
if (((__nm_blt(t_686.clone(), Big::S(0i64))) | (((__nm_blt(t_687.clone(), Big::S(0i64))) | (((__nm_blt(t_688.clone(), t_686.clone())) | (__nm_blt(__nm_bsub(t_688.clone(), t_686.clone()), t_687.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_689 = (((__nm_btos(t_686.clone())) as u64)).wrapping_add(((__nm_btos(t_687.clone())) as u64));
if ((((((__nm_sbound(&*{t_685.clone()}, ((__nm_btos(t_686.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_685.clone()}, t_689)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_690 = __nm_sslice(&*{t_685}, ((__nm_btos(t_686)) as u64), ((__nm_btos(t_687)) as u64));
t_691 = __nm_cat(t_630, &*{t_690});
t_692 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_693 = __nm_cat(t_691, &*{t_692});
t_694 = Big::S(1i64);
t_695 = Big::S(36i64);
t_696 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_694.clone(), Big::S(0i64))) | (((__nm_blt(t_695.clone(), Big::S(0i64))) | (((__nm_blt(t_696.clone(), t_694.clone())) | (__nm_blt(__nm_bsub(t_696.clone(), t_694.clone()), t_695.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_697 = (((__nm_btos(t_694.clone())) as u64)).wrapping_add(((__nm_btos(t_695.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_694.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_697)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_698 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_694)) as u64), ((__nm_btos(t_695)) as u64));
t_699 = Big::S(0i64);
t_700 = Big::S(8i64);
t_701 = __nm_bofu(((__nm_sblen(&*{t_698.clone()})) as u128));
if (((__nm_blt(t_699.clone(), Big::S(0i64))) | (((__nm_blt(t_700.clone(), Big::S(0i64))) | (((__nm_blt(t_701.clone(), t_699.clone())) | (__nm_blt(__nm_bsub(t_701.clone(), t_699.clone()), t_700.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_702 = (((__nm_btos(t_699.clone())) as u64)).wrapping_add(((__nm_btos(t_700.clone())) as u64));
if ((((((__nm_sbound(&*{t_698.clone()}, ((__nm_btos(t_699.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_698.clone()}, t_702)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_703 = __nm_sslice(&*{t_698}, ((__nm_btos(t_699)) as u64), ((__nm_btos(t_700)) as u64));
t_704 = Big::S(1i64);
t_705 = Big::S(36i64);
t_706 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_704.clone(), Big::S(0i64))) | (((__nm_blt(t_705.clone(), Big::S(0i64))) | (((__nm_blt(t_706.clone(), t_704.clone())) | (__nm_blt(__nm_bsub(t_706.clone(), t_704.clone()), t_705.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_707 = (((__nm_btos(t_704.clone())) as u64)).wrapping_add(((__nm_btos(t_705.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_704.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_707)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_708 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_704)) as u64), ((__nm_btos(t_705)) as u64));
t_709 = Big::S(9i64);
t_710 = Big::S(4i64);
t_711 = __nm_bofu(((__nm_sblen(&*{t_708.clone()})) as u128));
if (((__nm_blt(t_709.clone(), Big::S(0i64))) | (((__nm_blt(t_710.clone(), Big::S(0i64))) | (((__nm_blt(t_711.clone(), t_709.clone())) | (__nm_blt(__nm_bsub(t_711.clone(), t_709.clone()), t_710.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_712 = (((__nm_btos(t_709.clone())) as u64)).wrapping_add(((__nm_btos(t_710.clone())) as u64));
if ((((((__nm_sbound(&*{t_708.clone()}, ((__nm_btos(t_709.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_708.clone()}, t_712)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_713 = __nm_sslice(&*{t_708}, ((__nm_btos(t_709)) as u64), ((__nm_btos(t_710)) as u64));
t_714 = __nm_cat(t_703, &*{t_713});
t_715 = Big::S(1i64);
t_716 = Big::S(36i64);
t_717 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_715.clone(), Big::S(0i64))) | (((__nm_blt(t_716.clone(), Big::S(0i64))) | (((__nm_blt(t_717.clone(), t_715.clone())) | (__nm_blt(__nm_bsub(t_717.clone(), t_715.clone()), t_716.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_718 = (((__nm_btos(t_715.clone())) as u64)).wrapping_add(((__nm_btos(t_716.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_715.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_718)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_719 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_715)) as u64), ((__nm_btos(t_716)) as u64));
t_720 = Big::S(14i64);
t_721 = Big::S(4i64);
t_722 = __nm_bofu(((__nm_sblen(&*{t_719.clone()})) as u128));
if (((__nm_blt(t_720.clone(), Big::S(0i64))) | (((__nm_blt(t_721.clone(), Big::S(0i64))) | (((__nm_blt(t_722.clone(), t_720.clone())) | (__nm_blt(__nm_bsub(t_722.clone(), t_720.clone()), t_721.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_723 = (((__nm_btos(t_720.clone())) as u64)).wrapping_add(((__nm_btos(t_721.clone())) as u64));
if ((((((__nm_sbound(&*{t_719.clone()}, ((__nm_btos(t_720.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_719.clone()}, t_723)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_724 = __nm_sslice(&*{t_719}, ((__nm_btos(t_720)) as u64), ((__nm_btos(t_721)) as u64));
t_725 = __nm_cat(t_714, &*{t_724});
t_726 = Big::S(1i64);
t_727 = Big::S(36i64);
t_728 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_726.clone(), Big::S(0i64))) | (((__nm_blt(t_727.clone(), Big::S(0i64))) | (((__nm_blt(t_728.clone(), t_726.clone())) | (__nm_blt(__nm_bsub(t_728.clone(), t_726.clone()), t_727.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_729 = (((__nm_btos(t_726.clone())) as u64)).wrapping_add(((__nm_btos(t_727.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_726.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_729)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_730 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_726)) as u64), ((__nm_btos(t_727)) as u64));
t_731 = Big::S(19i64);
t_732 = Big::S(4i64);
t_733 = __nm_bofu(((__nm_sblen(&*{t_730.clone()})) as u128));
if (((__nm_blt(t_731.clone(), Big::S(0i64))) | (((__nm_blt(t_732.clone(), Big::S(0i64))) | (((__nm_blt(t_733.clone(), t_731.clone())) | (__nm_blt(__nm_bsub(t_733.clone(), t_731.clone()), t_732.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_734 = (((__nm_btos(t_731.clone())) as u64)).wrapping_add(((__nm_btos(t_732.clone())) as u64));
if ((((((__nm_sbound(&*{t_730.clone()}, ((__nm_btos(t_731.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_730.clone()}, t_734)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_735 = __nm_sslice(&*{t_730}, ((__nm_btos(t_731)) as u64), ((__nm_btos(t_732)) as u64));
t_736 = __nm_cat(t_725, &*{t_735});
t_737 = Big::S(1i64);
t_738 = Big::S(36i64);
t_739 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_737.clone(), Big::S(0i64))) | (((__nm_blt(t_738.clone(), Big::S(0i64))) | (((__nm_blt(t_739.clone(), t_737.clone())) | (__nm_blt(__nm_bsub(t_739.clone(), t_737.clone()), t_738.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_740 = (((__nm_btos(t_737.clone())) as u64)).wrapping_add(((__nm_btos(t_738.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_737.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_740)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_741 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_737)) as u64), ((__nm_btos(t_738)) as u64));
t_742 = Big::S(24i64);
t_743 = Big::S(12i64);
t_744 = __nm_bofu(((__nm_sblen(&*{t_741.clone()})) as u128));
if (((__nm_blt(t_742.clone(), Big::S(0i64))) | (((__nm_blt(t_743.clone(), Big::S(0i64))) | (((__nm_blt(t_744.clone(), t_742.clone())) | (__nm_blt(__nm_bsub(t_744.clone(), t_742.clone()), t_743.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_745 = (((__nm_btos(t_742.clone())) as u64)).wrapping_add(((__nm_btos(t_743.clone())) as u64));
if ((((((__nm_sbound(&*{t_741.clone()}, ((__nm_btos(t_742.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_741.clone()}, t_745)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_746 = __nm_sslice(&*{t_741}, ((__nm_btos(t_742)) as u64), ((__nm_btos(t_743)) as u64));
t_747 = __nm_cat(t_736, &*{t_746});
t_748 = k_std_str_lower_ascii_e68674d5(t_747);
t_749 = Big::S(16i64);
t_750 = Big::S(4i64);
t_751 = __nm_bofu(((__nm_sblen(&*{t_748.clone()})) as u128));
if (((__nm_blt(t_749.clone(), Big::S(0i64))) | (((__nm_blt(t_750.clone(), Big::S(0i64))) | (((__nm_blt(t_751.clone(), t_749.clone())) | (__nm_blt(__nm_bsub(t_751.clone(), t_749.clone()), t_750.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_752 = (((__nm_btos(t_749.clone())) as u64)).wrapping_add(((__nm_btos(t_750.clone())) as u64));
if ((((((__nm_sbound(&*{t_748.clone()}, ((__nm_btos(t_749.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_748.clone()}, t_752)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_753 = __nm_sslice(&*{t_748}, ((__nm_btos(t_749)) as u64), ((__nm_btos(t_750)) as u64));
t_754 = __nm_cat(t_693, &*{t_753});
t_755 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_756 = __nm_cat(t_754, &*{t_755});
t_757 = Big::S(1i64);
t_758 = Big::S(36i64);
t_759 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_757.clone(), Big::S(0i64))) | (((__nm_blt(t_758.clone(), Big::S(0i64))) | (((__nm_blt(t_759.clone(), t_757.clone())) | (__nm_blt(__nm_bsub(t_759.clone(), t_757.clone()), t_758.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_760 = (((__nm_btos(t_757.clone())) as u64)).wrapping_add(((__nm_btos(t_758.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_757.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_760)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_761 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_757)) as u64), ((__nm_btos(t_758)) as u64));
t_762 = Big::S(0i64);
t_763 = Big::S(8i64);
t_764 = __nm_bofu(((__nm_sblen(&*{t_761.clone()})) as u128));
if (((__nm_blt(t_762.clone(), Big::S(0i64))) | (((__nm_blt(t_763.clone(), Big::S(0i64))) | (((__nm_blt(t_764.clone(), t_762.clone())) | (__nm_blt(__nm_bsub(t_764.clone(), t_762.clone()), t_763.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_765 = (((__nm_btos(t_762.clone())) as u64)).wrapping_add(((__nm_btos(t_763.clone())) as u64));
if ((((((__nm_sbound(&*{t_761.clone()}, ((__nm_btos(t_762.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_761.clone()}, t_765)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_766 = __nm_sslice(&*{t_761}, ((__nm_btos(t_762)) as u64), ((__nm_btos(t_763)) as u64));
t_767 = Big::S(1i64);
t_768 = Big::S(36i64);
t_769 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_767.clone(), Big::S(0i64))) | (((__nm_blt(t_768.clone(), Big::S(0i64))) | (((__nm_blt(t_769.clone(), t_767.clone())) | (__nm_blt(__nm_bsub(t_769.clone(), t_767.clone()), t_768.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_770 = (((__nm_btos(t_767.clone())) as u64)).wrapping_add(((__nm_btos(t_768.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_767.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_770)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_771 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_767)) as u64), ((__nm_btos(t_768)) as u64));
t_772 = Big::S(9i64);
t_773 = Big::S(4i64);
t_774 = __nm_bofu(((__nm_sblen(&*{t_771.clone()})) as u128));
if (((__nm_blt(t_772.clone(), Big::S(0i64))) | (((__nm_blt(t_773.clone(), Big::S(0i64))) | (((__nm_blt(t_774.clone(), t_772.clone())) | (__nm_blt(__nm_bsub(t_774.clone(), t_772.clone()), t_773.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_775 = (((__nm_btos(t_772.clone())) as u64)).wrapping_add(((__nm_btos(t_773.clone())) as u64));
if ((((((__nm_sbound(&*{t_771.clone()}, ((__nm_btos(t_772.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_771.clone()}, t_775)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_776 = __nm_sslice(&*{t_771}, ((__nm_btos(t_772)) as u64), ((__nm_btos(t_773)) as u64));
t_777 = __nm_cat(t_766, &*{t_776});
t_778 = Big::S(1i64);
t_779 = Big::S(36i64);
t_780 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_778.clone(), Big::S(0i64))) | (((__nm_blt(t_779.clone(), Big::S(0i64))) | (((__nm_blt(t_780.clone(), t_778.clone())) | (__nm_blt(__nm_bsub(t_780.clone(), t_778.clone()), t_779.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_781 = (((__nm_btos(t_778.clone())) as u64)).wrapping_add(((__nm_btos(t_779.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_778.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_781)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_782 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_778)) as u64), ((__nm_btos(t_779)) as u64));
t_783 = Big::S(14i64);
t_784 = Big::S(4i64);
t_785 = __nm_bofu(((__nm_sblen(&*{t_782.clone()})) as u128));
if (((__nm_blt(t_783.clone(), Big::S(0i64))) | (((__nm_blt(t_784.clone(), Big::S(0i64))) | (((__nm_blt(t_785.clone(), t_783.clone())) | (__nm_blt(__nm_bsub(t_785.clone(), t_783.clone()), t_784.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_786 = (((__nm_btos(t_783.clone())) as u64)).wrapping_add(((__nm_btos(t_784.clone())) as u64));
if ((((((__nm_sbound(&*{t_782.clone()}, ((__nm_btos(t_783.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_782.clone()}, t_786)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_787 = __nm_sslice(&*{t_782}, ((__nm_btos(t_783)) as u64), ((__nm_btos(t_784)) as u64));
t_788 = __nm_cat(t_777, &*{t_787});
t_789 = Big::S(1i64);
t_790 = Big::S(36i64);
t_791 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_789.clone(), Big::S(0i64))) | (((__nm_blt(t_790.clone(), Big::S(0i64))) | (((__nm_blt(t_791.clone(), t_789.clone())) | (__nm_blt(__nm_bsub(t_791.clone(), t_789.clone()), t_790.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_792 = (((__nm_btos(t_789.clone())) as u64)).wrapping_add(((__nm_btos(t_790.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_789.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_792)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_793 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_789)) as u64), ((__nm_btos(t_790)) as u64));
t_794 = Big::S(19i64);
t_795 = Big::S(4i64);
t_796 = __nm_bofu(((__nm_sblen(&*{t_793.clone()})) as u128));
if (((__nm_blt(t_794.clone(), Big::S(0i64))) | (((__nm_blt(t_795.clone(), Big::S(0i64))) | (((__nm_blt(t_796.clone(), t_794.clone())) | (__nm_blt(__nm_bsub(t_796.clone(), t_794.clone()), t_795.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_797 = (((__nm_btos(t_794.clone())) as u64)).wrapping_add(((__nm_btos(t_795.clone())) as u64));
if ((((((__nm_sbound(&*{t_793.clone()}, ((__nm_btos(t_794.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_793.clone()}, t_797)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_798 = __nm_sslice(&*{t_793}, ((__nm_btos(t_794)) as u64), ((__nm_btos(t_795)) as u64));
t_799 = __nm_cat(t_788, &*{t_798});
t_800 = Big::S(1i64);
t_801 = Big::S(36i64);
t_802 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_800.clone(), Big::S(0i64))) | (((__nm_blt(t_801.clone(), Big::S(0i64))) | (((__nm_blt(t_802.clone(), t_800.clone())) | (__nm_blt(__nm_bsub(t_802.clone(), t_800.clone()), t_801.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_803 = (((__nm_btos(t_800.clone())) as u64)).wrapping_add(((__nm_btos(t_801.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_800.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_803)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_804 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_800)) as u64), ((__nm_btos(t_801)) as u64));
t_805 = Big::S(24i64);
t_806 = Big::S(12i64);
t_807 = __nm_bofu(((__nm_sblen(&*{t_804.clone()})) as u128));
if (((__nm_blt(t_805.clone(), Big::S(0i64))) | (((__nm_blt(t_806.clone(), Big::S(0i64))) | (((__nm_blt(t_807.clone(), t_805.clone())) | (__nm_blt(__nm_bsub(t_807.clone(), t_805.clone()), t_806.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_808 = (((__nm_btos(t_805.clone())) as u64)).wrapping_add(((__nm_btos(t_806.clone())) as u64));
if ((((((__nm_sbound(&*{t_804.clone()}, ((__nm_btos(t_805.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_804.clone()}, t_808)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_809 = __nm_sslice(&*{t_804}, ((__nm_btos(t_805)) as u64), ((__nm_btos(t_806)) as u64));
t_810 = __nm_cat(t_799, &*{t_809});
t_811 = k_std_str_lower_ascii_e68674d5(t_810);
t_812 = Big::S(20i64);
t_813 = Big::S(12i64);
t_814 = __nm_bofu(((__nm_sblen(&*{t_811.clone()})) as u128));
if (((__nm_blt(t_812.clone(), Big::S(0i64))) | (((__nm_blt(t_813.clone(), Big::S(0i64))) | (((__nm_blt(t_814.clone(), t_812.clone())) | (__nm_blt(__nm_bsub(t_814.clone(), t_812.clone()), t_813.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_815 = (((__nm_btos(t_812.clone())) as u64)).wrapping_add(((__nm_btos(t_813.clone())) as u64));
if ((((((__nm_sbound(&*{t_811.clone()}, ((__nm_btos(t_812.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_811.clone()}, t_815)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_816 = __nm_sslice(&*{t_811}, ((__nm_btos(t_812)) as u64), ((__nm_btos(t_813)) as u64));
t_817 = __nm_cat(t_756, &*{t_816});
r_818 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_817)) };
} else {
r_818 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
r_819 = r_818;
} else {
r_819 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
r_820 = r_819;
} else {
r_820 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
r_1275 = r_820;
} else {
t_821 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
t_822 = Big::S(45i64);
t_823 = __nm_beq(t_821, t_822);
if (t_823) != 0 {
t_824 = Big::S(0i64);
t_825 = Big::S(9i64);
t_826 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_824.clone(), Big::S(0i64))) | (((__nm_blt(t_825.clone(), Big::S(0i64))) | (((__nm_blt(t_826.clone(), t_824.clone())) | (__nm_blt(__nm_bsub(t_826.clone(), t_824.clone()), t_825.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_827 = (((__nm_btos(t_824.clone())) as u64)).wrapping_add(((__nm_btos(t_825.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_824.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_827)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_828 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_824)) as u64), ((__nm_btos(t_825)) as u64));
t_829 = k_std_str_lower_ascii_e68674d5(t_828);
t_830 = k_strata_substrate_subscribe_Selector_from_db4326ae_kc34165d0();
t_831 = __nm_seq(&*{t_829}, &*{t_830});
if (t_831) != 0 {
t_832 = Big::S(9i64);
t_833 = Big::S(36i64);
t_834 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_832.clone(), Big::S(0i64))) | (((__nm_blt(t_833.clone(), Big::S(0i64))) | (((__nm_blt(t_834.clone(), t_832.clone())) | (__nm_blt(__nm_bsub(t_834.clone(), t_832.clone()), t_833.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_835 = (((__nm_btos(t_832.clone())) as u64)).wrapping_add(((__nm_btos(t_833.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_832.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_835)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_836 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_832)) as u64), ((__nm_btos(t_833)) as u64));
t_837 = Big::S(8i64);
t_838 = __nm_bofu(((__nm_sblen(&*{t_836.clone()})) as u128));
if (((__nm_blt(t_837.clone(), Big::S(0i64))) | (__nm_ble(t_838, t_837.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_839 = __nm_sbat(&*{t_836}, ((__nm_btos(t_837)) as u64));
t_840 = __nm_bofu(((t_839) as u128));
t_841 = Big::S(45i64);
t_842 = __nm_beq(t_840, t_841);
t_843 = Big::S(9i64);
t_844 = Big::S(36i64);
t_845 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_843.clone(), Big::S(0i64))) | (((__nm_blt(t_844.clone(), Big::S(0i64))) | (((__nm_blt(t_845.clone(), t_843.clone())) | (__nm_blt(__nm_bsub(t_845.clone(), t_843.clone()), t_844.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_846 = (((__nm_btos(t_843.clone())) as u64)).wrapping_add(((__nm_btos(t_844.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_843.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_846)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_847 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_843)) as u64), ((__nm_btos(t_844)) as u64));
t_848 = Big::S(13i64);
t_849 = __nm_bofu(((__nm_sblen(&*{t_847.clone()})) as u128));
if (((__nm_blt(t_848.clone(), Big::S(0i64))) | (__nm_ble(t_849, t_848.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_850 = __nm_sbat(&*{t_847}, ((__nm_btos(t_848)) as u64));
t_851 = __nm_bofu(((t_850) as u128));
t_852 = Big::S(45i64);
t_853 = __nm_beq(t_851, t_852);
t_854 = ((t_842) & (t_853));
t_855 = Big::S(9i64);
t_856 = Big::S(36i64);
t_857 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_855.clone(), Big::S(0i64))) | (((__nm_blt(t_856.clone(), Big::S(0i64))) | (((__nm_blt(t_857.clone(), t_855.clone())) | (__nm_blt(__nm_bsub(t_857.clone(), t_855.clone()), t_856.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_858 = (((__nm_btos(t_855.clone())) as u64)).wrapping_add(((__nm_btos(t_856.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_855.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_858)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_859 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_855)) as u64), ((__nm_btos(t_856)) as u64));
t_860 = Big::S(18i64);
t_861 = __nm_bofu(((__nm_sblen(&*{t_859.clone()})) as u128));
if (((__nm_blt(t_860.clone(), Big::S(0i64))) | (__nm_ble(t_861, t_860.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_862 = __nm_sbat(&*{t_859}, ((__nm_btos(t_860)) as u64));
t_863 = __nm_bofu(((t_862) as u128));
t_864 = Big::S(45i64);
t_865 = __nm_beq(t_863, t_864);
t_866 = ((t_854) & (t_865));
t_867 = Big::S(9i64);
t_868 = Big::S(36i64);
t_869 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_867.clone(), Big::S(0i64))) | (((__nm_blt(t_868.clone(), Big::S(0i64))) | (((__nm_blt(t_869.clone(), t_867.clone())) | (__nm_blt(__nm_bsub(t_869.clone(), t_867.clone()), t_868.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_870 = (((__nm_btos(t_867.clone())) as u64)).wrapping_add(((__nm_btos(t_868.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_867.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_870)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_871 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_867)) as u64), ((__nm_btos(t_868)) as u64));
t_872 = Big::S(23i64);
t_873 = __nm_bofu(((__nm_sblen(&*{t_871.clone()})) as u128));
if (((__nm_blt(t_872.clone(), Big::S(0i64))) | (__nm_ble(t_873, t_872.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_874 = __nm_sbat(&*{t_871}, ((__nm_btos(t_872)) as u64));
t_875 = __nm_bofu(((t_874) as u128));
t_876 = Big::S(45i64);
t_877 = __nm_beq(t_875, t_876);
t_878 = ((t_866) & (t_877));
if (t_878) != 0 {
t_902 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_879(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_903 = Big::S(9i64);
t_904 = Big::S(36i64);
t_905 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_903.clone(), Big::S(0i64))) | (((__nm_blt(t_904.clone(), Big::S(0i64))) | (((__nm_blt(t_905.clone(), t_903.clone())) | (__nm_blt(__nm_bsub(t_905.clone(), t_903.clone()), t_904.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_906 = (((__nm_btos(t_903.clone())) as u64)).wrapping_add(((__nm_btos(t_904.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_903.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_906)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_907 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_903)) as u64), ((__nm_btos(t_904)) as u64));
t_908 = Big::S(0i64);
t_909 = Big::S(8i64);
t_910 = __nm_bofu(((__nm_sblen(&*{t_907.clone()})) as u128));
if (((__nm_blt(t_908.clone(), Big::S(0i64))) | (((__nm_blt(t_909.clone(), Big::S(0i64))) | (((__nm_blt(t_910.clone(), t_908.clone())) | (__nm_blt(__nm_bsub(t_910.clone(), t_908.clone()), t_909.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_911 = (((__nm_btos(t_908.clone())) as u64)).wrapping_add(((__nm_btos(t_909.clone())) as u64));
if ((((((__nm_sbound(&*{t_907.clone()}, ((__nm_btos(t_908.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_907.clone()}, t_911)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_912 = __nm_sslice(&*{t_907}, ((__nm_btos(t_908)) as u64), ((__nm_btos(t_909)) as u64));
t_913 = Big::S(9i64);
t_914 = Big::S(36i64);
t_915 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_913.clone(), Big::S(0i64))) | (((__nm_blt(t_914.clone(), Big::S(0i64))) | (((__nm_blt(t_915.clone(), t_913.clone())) | (__nm_blt(__nm_bsub(t_915.clone(), t_913.clone()), t_914.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_916 = (((__nm_btos(t_913.clone())) as u64)).wrapping_add(((__nm_btos(t_914.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_913.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_916)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_917 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_913)) as u64), ((__nm_btos(t_914)) as u64));
t_918 = Big::S(9i64);
t_919 = Big::S(4i64);
t_920 = __nm_bofu(((__nm_sblen(&*{t_917.clone()})) as u128));
if (((__nm_blt(t_918.clone(), Big::S(0i64))) | (((__nm_blt(t_919.clone(), Big::S(0i64))) | (((__nm_blt(t_920.clone(), t_918.clone())) | (__nm_blt(__nm_bsub(t_920.clone(), t_918.clone()), t_919.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_921 = (((__nm_btos(t_918.clone())) as u64)).wrapping_add(((__nm_btos(t_919.clone())) as u64));
if ((((((__nm_sbound(&*{t_917.clone()}, ((__nm_btos(t_918.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_917.clone()}, t_921)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_922 = __nm_sslice(&*{t_917}, ((__nm_btos(t_918)) as u64), ((__nm_btos(t_919)) as u64));
t_923 = __nm_cat(t_912, &*{t_922});
t_924 = Big::S(9i64);
t_925 = Big::S(36i64);
t_926 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_924.clone(), Big::S(0i64))) | (((__nm_blt(t_925.clone(), Big::S(0i64))) | (((__nm_blt(t_926.clone(), t_924.clone())) | (__nm_blt(__nm_bsub(t_926.clone(), t_924.clone()), t_925.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_927 = (((__nm_btos(t_924.clone())) as u64)).wrapping_add(((__nm_btos(t_925.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_924.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_927)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_928 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_924)) as u64), ((__nm_btos(t_925)) as u64));
t_929 = Big::S(14i64);
t_930 = Big::S(4i64);
t_931 = __nm_bofu(((__nm_sblen(&*{t_928.clone()})) as u128));
if (((__nm_blt(t_929.clone(), Big::S(0i64))) | (((__nm_blt(t_930.clone(), Big::S(0i64))) | (((__nm_blt(t_931.clone(), t_929.clone())) | (__nm_blt(__nm_bsub(t_931.clone(), t_929.clone()), t_930.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_932 = (((__nm_btos(t_929.clone())) as u64)).wrapping_add(((__nm_btos(t_930.clone())) as u64));
if ((((((__nm_sbound(&*{t_928.clone()}, ((__nm_btos(t_929.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_928.clone()}, t_932)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_933 = __nm_sslice(&*{t_928}, ((__nm_btos(t_929)) as u64), ((__nm_btos(t_930)) as u64));
t_934 = __nm_cat(t_923, &*{t_933});
t_935 = Big::S(9i64);
t_936 = Big::S(36i64);
t_937 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_935.clone(), Big::S(0i64))) | (((__nm_blt(t_936.clone(), Big::S(0i64))) | (((__nm_blt(t_937.clone(), t_935.clone())) | (__nm_blt(__nm_bsub(t_937.clone(), t_935.clone()), t_936.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_938 = (((__nm_btos(t_935.clone())) as u64)).wrapping_add(((__nm_btos(t_936.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_935.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_938)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_939 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_935)) as u64), ((__nm_btos(t_936)) as u64));
t_940 = Big::S(19i64);
t_941 = Big::S(4i64);
t_942 = __nm_bofu(((__nm_sblen(&*{t_939.clone()})) as u128));
if (((__nm_blt(t_940.clone(), Big::S(0i64))) | (((__nm_blt(t_941.clone(), Big::S(0i64))) | (((__nm_blt(t_942.clone(), t_940.clone())) | (__nm_blt(__nm_bsub(t_942.clone(), t_940.clone()), t_941.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_943 = (((__nm_btos(t_940.clone())) as u64)).wrapping_add(((__nm_btos(t_941.clone())) as u64));
if ((((((__nm_sbound(&*{t_939.clone()}, ((__nm_btos(t_940.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_939.clone()}, t_943)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_944 = __nm_sslice(&*{t_939}, ((__nm_btos(t_940)) as u64), ((__nm_btos(t_941)) as u64));
t_945 = __nm_cat(t_934, &*{t_944});
t_946 = Big::S(9i64);
t_947 = Big::S(36i64);
t_948 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_946.clone(), Big::S(0i64))) | (((__nm_blt(t_947.clone(), Big::S(0i64))) | (((__nm_blt(t_948.clone(), t_946.clone())) | (__nm_blt(__nm_bsub(t_948.clone(), t_946.clone()), t_947.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_949 = (((__nm_btos(t_946.clone())) as u64)).wrapping_add(((__nm_btos(t_947.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_946.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_949)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_950 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_946)) as u64), ((__nm_btos(t_947)) as u64));
t_951 = Big::S(24i64);
t_952 = Big::S(12i64);
t_953 = __nm_bofu(((__nm_sblen(&*{t_950.clone()})) as u128));
if (((__nm_blt(t_951.clone(), Big::S(0i64))) | (((__nm_blt(t_952.clone(), Big::S(0i64))) | (((__nm_blt(t_953.clone(), t_951.clone())) | (__nm_blt(__nm_bsub(t_953.clone(), t_951.clone()), t_952.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_954 = (((__nm_btos(t_951.clone())) as u64)).wrapping_add(((__nm_btos(t_952.clone())) as u64));
if ((((((__nm_sbound(&*{t_950.clone()}, ((__nm_btos(t_951.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_950.clone()}, t_954)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_955 = __nm_sslice(&*{t_950}, ((__nm_btos(t_951)) as u64), ((__nm_btos(t_952)) as u64));
t_956 = __nm_cat(t_945, &*{t_955});
t_957 = k_std_str_bytes_33c0a508(t_956);
t_958 = k_std_array_all_2c953a97_u(t_902, t_957);
if (t_958) != 0 {
t_959 = Big::S(9i64);
t_960 = Big::S(36i64);
t_961 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_959.clone(), Big::S(0i64))) | (((__nm_blt(t_960.clone(), Big::S(0i64))) | (((__nm_blt(t_961.clone(), t_959.clone())) | (__nm_blt(__nm_bsub(t_961.clone(), t_959.clone()), t_960.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_962 = (((__nm_btos(t_959.clone())) as u64)).wrapping_add(((__nm_btos(t_960.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_959.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_962)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_963 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_959)) as u64), ((__nm_btos(t_960)) as u64));
t_964 = Big::S(0i64);
t_965 = Big::S(8i64);
t_966 = __nm_bofu(((__nm_sblen(&*{t_963.clone()})) as u128));
if (((__nm_blt(t_964.clone(), Big::S(0i64))) | (((__nm_blt(t_965.clone(), Big::S(0i64))) | (((__nm_blt(t_966.clone(), t_964.clone())) | (__nm_blt(__nm_bsub(t_966.clone(), t_964.clone()), t_965.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_967 = (((__nm_btos(t_964.clone())) as u64)).wrapping_add(((__nm_btos(t_965.clone())) as u64));
if ((((((__nm_sbound(&*{t_963.clone()}, ((__nm_btos(t_964.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_963.clone()}, t_967)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_968 = __nm_sslice(&*{t_963}, ((__nm_btos(t_964)) as u64), ((__nm_btos(t_965)) as u64));
t_969 = Big::S(9i64);
t_970 = Big::S(36i64);
t_971 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_969.clone(), Big::S(0i64))) | (((__nm_blt(t_970.clone(), Big::S(0i64))) | (((__nm_blt(t_971.clone(), t_969.clone())) | (__nm_blt(__nm_bsub(t_971.clone(), t_969.clone()), t_970.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_972 = (((__nm_btos(t_969.clone())) as u64)).wrapping_add(((__nm_btos(t_970.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_969.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_972)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_973 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_969)) as u64), ((__nm_btos(t_970)) as u64));
t_974 = Big::S(9i64);
t_975 = Big::S(4i64);
t_976 = __nm_bofu(((__nm_sblen(&*{t_973.clone()})) as u128));
if (((__nm_blt(t_974.clone(), Big::S(0i64))) | (((__nm_blt(t_975.clone(), Big::S(0i64))) | (((__nm_blt(t_976.clone(), t_974.clone())) | (__nm_blt(__nm_bsub(t_976.clone(), t_974.clone()), t_975.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_977 = (((__nm_btos(t_974.clone())) as u64)).wrapping_add(((__nm_btos(t_975.clone())) as u64));
if ((((((__nm_sbound(&*{t_973.clone()}, ((__nm_btos(t_974.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_973.clone()}, t_977)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_978 = __nm_sslice(&*{t_973}, ((__nm_btos(t_974)) as u64), ((__nm_btos(t_975)) as u64));
t_979 = __nm_cat(t_968, &*{t_978});
t_980 = Big::S(9i64);
t_981 = Big::S(36i64);
t_982 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_980.clone(), Big::S(0i64))) | (((__nm_blt(t_981.clone(), Big::S(0i64))) | (((__nm_blt(t_982.clone(), t_980.clone())) | (__nm_blt(__nm_bsub(t_982.clone(), t_980.clone()), t_981.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_983 = (((__nm_btos(t_980.clone())) as u64)).wrapping_add(((__nm_btos(t_981.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_980.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_983)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_984 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_980)) as u64), ((__nm_btos(t_981)) as u64));
t_985 = Big::S(14i64);
t_986 = Big::S(4i64);
t_987 = __nm_bofu(((__nm_sblen(&*{t_984.clone()})) as u128));
if (((__nm_blt(t_985.clone(), Big::S(0i64))) | (((__nm_blt(t_986.clone(), Big::S(0i64))) | (((__nm_blt(t_987.clone(), t_985.clone())) | (__nm_blt(__nm_bsub(t_987.clone(), t_985.clone()), t_986.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_988 = (((__nm_btos(t_985.clone())) as u64)).wrapping_add(((__nm_btos(t_986.clone())) as u64));
if ((((((__nm_sbound(&*{t_984.clone()}, ((__nm_btos(t_985.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_984.clone()}, t_988)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_989 = __nm_sslice(&*{t_984}, ((__nm_btos(t_985)) as u64), ((__nm_btos(t_986)) as u64));
t_990 = __nm_cat(t_979, &*{t_989});
t_991 = Big::S(9i64);
t_992 = Big::S(36i64);
t_993 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_991.clone(), Big::S(0i64))) | (((__nm_blt(t_992.clone(), Big::S(0i64))) | (((__nm_blt(t_993.clone(), t_991.clone())) | (__nm_blt(__nm_bsub(t_993.clone(), t_991.clone()), t_992.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_994 = (((__nm_btos(t_991.clone())) as u64)).wrapping_add(((__nm_btos(t_992.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_991.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_994)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_995 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_991)) as u64), ((__nm_btos(t_992)) as u64));
t_996 = Big::S(19i64);
t_997 = Big::S(4i64);
t_998 = __nm_bofu(((__nm_sblen(&*{t_995.clone()})) as u128));
if (((__nm_blt(t_996.clone(), Big::S(0i64))) | (((__nm_blt(t_997.clone(), Big::S(0i64))) | (((__nm_blt(t_998.clone(), t_996.clone())) | (__nm_blt(__nm_bsub(t_998.clone(), t_996.clone()), t_997.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_999 = (((__nm_btos(t_996.clone())) as u64)).wrapping_add(((__nm_btos(t_997.clone())) as u64));
if ((((((__nm_sbound(&*{t_995.clone()}, ((__nm_btos(t_996.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_995.clone()}, t_999)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1000 = __nm_sslice(&*{t_995}, ((__nm_btos(t_996)) as u64), ((__nm_btos(t_997)) as u64));
t_1001 = __nm_cat(t_990, &*{t_1000});
t_1002 = Big::S(9i64);
t_1003 = Big::S(36i64);
t_1004 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1002.clone(), Big::S(0i64))) | (((__nm_blt(t_1003.clone(), Big::S(0i64))) | (((__nm_blt(t_1004.clone(), t_1002.clone())) | (__nm_blt(__nm_bsub(t_1004.clone(), t_1002.clone()), t_1003.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1005 = (((__nm_btos(t_1002.clone())) as u64)).wrapping_add(((__nm_btos(t_1003.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1002.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1005)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1006 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1002)) as u64), ((__nm_btos(t_1003)) as u64));
t_1007 = Big::S(24i64);
t_1008 = Big::S(12i64);
t_1009 = __nm_bofu(((__nm_sblen(&*{t_1006.clone()})) as u128));
if (((__nm_blt(t_1007.clone(), Big::S(0i64))) | (((__nm_blt(t_1008.clone(), Big::S(0i64))) | (((__nm_blt(t_1009.clone(), t_1007.clone())) | (__nm_blt(__nm_bsub(t_1009.clone(), t_1007.clone()), t_1008.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1010 = (((__nm_btos(t_1007.clone())) as u64)).wrapping_add(((__nm_btos(t_1008.clone())) as u64));
if ((((((__nm_sbound(&*{t_1006.clone()}, ((__nm_btos(t_1007.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1006.clone()}, t_1010)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1011 = __nm_sslice(&*{t_1006}, ((__nm_btos(t_1007)) as u64), ((__nm_btos(t_1008)) as u64));
t_1012 = __nm_cat(t_1001, &*{t_1011});
t_1013 = k_std_str_lower_ascii_e68674d5(t_1012);
t_1014 = Big::S(0i64);
t_1015 = Big::S(8i64);
t_1016 = __nm_bofu(((__nm_sblen(&*{t_1013.clone()})) as u128));
if (((__nm_blt(t_1014.clone(), Big::S(0i64))) | (((__nm_blt(t_1015.clone(), Big::S(0i64))) | (((__nm_blt(t_1016.clone(), t_1014.clone())) | (__nm_blt(__nm_bsub(t_1016.clone(), t_1014.clone()), t_1015.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1017 = (((__nm_btos(t_1014.clone())) as u64)).wrapping_add(((__nm_btos(t_1015.clone())) as u64));
if ((((((__nm_sbound(&*{t_1013.clone()}, ((__nm_btos(t_1014.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1013.clone()}, t_1017)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1018 = __nm_sslice(&*{t_1013}, ((__nm_btos(t_1014)) as u64), ((__nm_btos(t_1015)) as u64));
t_1019 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_1020 = __nm_cat(t_1018, &*{t_1019});
t_1021 = Big::S(9i64);
t_1022 = Big::S(36i64);
t_1023 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1021.clone(), Big::S(0i64))) | (((__nm_blt(t_1022.clone(), Big::S(0i64))) | (((__nm_blt(t_1023.clone(), t_1021.clone())) | (__nm_blt(__nm_bsub(t_1023.clone(), t_1021.clone()), t_1022.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1024 = (((__nm_btos(t_1021.clone())) as u64)).wrapping_add(((__nm_btos(t_1022.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1021.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1024)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1025 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1021)) as u64), ((__nm_btos(t_1022)) as u64));
t_1026 = Big::S(0i64);
t_1027 = Big::S(8i64);
t_1028 = __nm_bofu(((__nm_sblen(&*{t_1025.clone()})) as u128));
if (((__nm_blt(t_1026.clone(), Big::S(0i64))) | (((__nm_blt(t_1027.clone(), Big::S(0i64))) | (((__nm_blt(t_1028.clone(), t_1026.clone())) | (__nm_blt(__nm_bsub(t_1028.clone(), t_1026.clone()), t_1027.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1029 = (((__nm_btos(t_1026.clone())) as u64)).wrapping_add(((__nm_btos(t_1027.clone())) as u64));
if ((((((__nm_sbound(&*{t_1025.clone()}, ((__nm_btos(t_1026.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1025.clone()}, t_1029)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1030 = __nm_sslice(&*{t_1025}, ((__nm_btos(t_1026)) as u64), ((__nm_btos(t_1027)) as u64));
t_1031 = Big::S(9i64);
t_1032 = Big::S(36i64);
t_1033 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1031.clone(), Big::S(0i64))) | (((__nm_blt(t_1032.clone(), Big::S(0i64))) | (((__nm_blt(t_1033.clone(), t_1031.clone())) | (__nm_blt(__nm_bsub(t_1033.clone(), t_1031.clone()), t_1032.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1034 = (((__nm_btos(t_1031.clone())) as u64)).wrapping_add(((__nm_btos(t_1032.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1031.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1034)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1035 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1031)) as u64), ((__nm_btos(t_1032)) as u64));
t_1036 = Big::S(9i64);
t_1037 = Big::S(4i64);
t_1038 = __nm_bofu(((__nm_sblen(&*{t_1035.clone()})) as u128));
if (((__nm_blt(t_1036.clone(), Big::S(0i64))) | (((__nm_blt(t_1037.clone(), Big::S(0i64))) | (((__nm_blt(t_1038.clone(), t_1036.clone())) | (__nm_blt(__nm_bsub(t_1038.clone(), t_1036.clone()), t_1037.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1039 = (((__nm_btos(t_1036.clone())) as u64)).wrapping_add(((__nm_btos(t_1037.clone())) as u64));
if ((((((__nm_sbound(&*{t_1035.clone()}, ((__nm_btos(t_1036.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1035.clone()}, t_1039)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1040 = __nm_sslice(&*{t_1035}, ((__nm_btos(t_1036)) as u64), ((__nm_btos(t_1037)) as u64));
t_1041 = __nm_cat(t_1030, &*{t_1040});
t_1042 = Big::S(9i64);
t_1043 = Big::S(36i64);
t_1044 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1042.clone(), Big::S(0i64))) | (((__nm_blt(t_1043.clone(), Big::S(0i64))) | (((__nm_blt(t_1044.clone(), t_1042.clone())) | (__nm_blt(__nm_bsub(t_1044.clone(), t_1042.clone()), t_1043.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1045 = (((__nm_btos(t_1042.clone())) as u64)).wrapping_add(((__nm_btos(t_1043.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1042.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1045)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1046 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1042)) as u64), ((__nm_btos(t_1043)) as u64));
t_1047 = Big::S(14i64);
t_1048 = Big::S(4i64);
t_1049 = __nm_bofu(((__nm_sblen(&*{t_1046.clone()})) as u128));
if (((__nm_blt(t_1047.clone(), Big::S(0i64))) | (((__nm_blt(t_1048.clone(), Big::S(0i64))) | (((__nm_blt(t_1049.clone(), t_1047.clone())) | (__nm_blt(__nm_bsub(t_1049.clone(), t_1047.clone()), t_1048.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1050 = (((__nm_btos(t_1047.clone())) as u64)).wrapping_add(((__nm_btos(t_1048.clone())) as u64));
if ((((((__nm_sbound(&*{t_1046.clone()}, ((__nm_btos(t_1047.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1046.clone()}, t_1050)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1051 = __nm_sslice(&*{t_1046}, ((__nm_btos(t_1047)) as u64), ((__nm_btos(t_1048)) as u64));
t_1052 = __nm_cat(t_1041, &*{t_1051});
t_1053 = Big::S(9i64);
t_1054 = Big::S(36i64);
t_1055 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1053.clone(), Big::S(0i64))) | (((__nm_blt(t_1054.clone(), Big::S(0i64))) | (((__nm_blt(t_1055.clone(), t_1053.clone())) | (__nm_blt(__nm_bsub(t_1055.clone(), t_1053.clone()), t_1054.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1056 = (((__nm_btos(t_1053.clone())) as u64)).wrapping_add(((__nm_btos(t_1054.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1053.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1056)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1057 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1053)) as u64), ((__nm_btos(t_1054)) as u64));
t_1058 = Big::S(19i64);
t_1059 = Big::S(4i64);
t_1060 = __nm_bofu(((__nm_sblen(&*{t_1057.clone()})) as u128));
if (((__nm_blt(t_1058.clone(), Big::S(0i64))) | (((__nm_blt(t_1059.clone(), Big::S(0i64))) | (((__nm_blt(t_1060.clone(), t_1058.clone())) | (__nm_blt(__nm_bsub(t_1060.clone(), t_1058.clone()), t_1059.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1061 = (((__nm_btos(t_1058.clone())) as u64)).wrapping_add(((__nm_btos(t_1059.clone())) as u64));
if ((((((__nm_sbound(&*{t_1057.clone()}, ((__nm_btos(t_1058.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1057.clone()}, t_1061)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1062 = __nm_sslice(&*{t_1057}, ((__nm_btos(t_1058)) as u64), ((__nm_btos(t_1059)) as u64));
t_1063 = __nm_cat(t_1052, &*{t_1062});
t_1064 = Big::S(9i64);
t_1065 = Big::S(36i64);
t_1066 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1064.clone(), Big::S(0i64))) | (((__nm_blt(t_1065.clone(), Big::S(0i64))) | (((__nm_blt(t_1066.clone(), t_1064.clone())) | (__nm_blt(__nm_bsub(t_1066.clone(), t_1064.clone()), t_1065.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1067 = (((__nm_btos(t_1064.clone())) as u64)).wrapping_add(((__nm_btos(t_1065.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1064.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1067)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1068 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1064)) as u64), ((__nm_btos(t_1065)) as u64));
t_1069 = Big::S(24i64);
t_1070 = Big::S(12i64);
t_1071 = __nm_bofu(((__nm_sblen(&*{t_1068.clone()})) as u128));
if (((__nm_blt(t_1069.clone(), Big::S(0i64))) | (((__nm_blt(t_1070.clone(), Big::S(0i64))) | (((__nm_blt(t_1071.clone(), t_1069.clone())) | (__nm_blt(__nm_bsub(t_1071.clone(), t_1069.clone()), t_1070.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1072 = (((__nm_btos(t_1069.clone())) as u64)).wrapping_add(((__nm_btos(t_1070.clone())) as u64));
if ((((((__nm_sbound(&*{t_1068.clone()}, ((__nm_btos(t_1069.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1068.clone()}, t_1072)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1073 = __nm_sslice(&*{t_1068}, ((__nm_btos(t_1069)) as u64), ((__nm_btos(t_1070)) as u64));
t_1074 = __nm_cat(t_1063, &*{t_1073});
t_1075 = k_std_str_lower_ascii_e68674d5(t_1074);
t_1076 = Big::S(8i64);
t_1077 = Big::S(4i64);
t_1078 = __nm_bofu(((__nm_sblen(&*{t_1075.clone()})) as u128));
if (((__nm_blt(t_1076.clone(), Big::S(0i64))) | (((__nm_blt(t_1077.clone(), Big::S(0i64))) | (((__nm_blt(t_1078.clone(), t_1076.clone())) | (__nm_blt(__nm_bsub(t_1078.clone(), t_1076.clone()), t_1077.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1079 = (((__nm_btos(t_1076.clone())) as u64)).wrapping_add(((__nm_btos(t_1077.clone())) as u64));
if ((((((__nm_sbound(&*{t_1075.clone()}, ((__nm_btos(t_1076.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1075.clone()}, t_1079)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1080 = __nm_sslice(&*{t_1075}, ((__nm_btos(t_1076)) as u64), ((__nm_btos(t_1077)) as u64));
t_1081 = __nm_cat(t_1020, &*{t_1080});
t_1082 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_1083 = __nm_cat(t_1081, &*{t_1082});
t_1084 = Big::S(9i64);
t_1085 = Big::S(36i64);
t_1086 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1084.clone(), Big::S(0i64))) | (((__nm_blt(t_1085.clone(), Big::S(0i64))) | (((__nm_blt(t_1086.clone(), t_1084.clone())) | (__nm_blt(__nm_bsub(t_1086.clone(), t_1084.clone()), t_1085.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1087 = (((__nm_btos(t_1084.clone())) as u64)).wrapping_add(((__nm_btos(t_1085.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1084.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1087)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1088 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1084)) as u64), ((__nm_btos(t_1085)) as u64));
t_1089 = Big::S(0i64);
t_1090 = Big::S(8i64);
t_1091 = __nm_bofu(((__nm_sblen(&*{t_1088.clone()})) as u128));
if (((__nm_blt(t_1089.clone(), Big::S(0i64))) | (((__nm_blt(t_1090.clone(), Big::S(0i64))) | (((__nm_blt(t_1091.clone(), t_1089.clone())) | (__nm_blt(__nm_bsub(t_1091.clone(), t_1089.clone()), t_1090.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1092 = (((__nm_btos(t_1089.clone())) as u64)).wrapping_add(((__nm_btos(t_1090.clone())) as u64));
if ((((((__nm_sbound(&*{t_1088.clone()}, ((__nm_btos(t_1089.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1088.clone()}, t_1092)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1093 = __nm_sslice(&*{t_1088}, ((__nm_btos(t_1089)) as u64), ((__nm_btos(t_1090)) as u64));
t_1094 = Big::S(9i64);
t_1095 = Big::S(36i64);
t_1096 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1094.clone(), Big::S(0i64))) | (((__nm_blt(t_1095.clone(), Big::S(0i64))) | (((__nm_blt(t_1096.clone(), t_1094.clone())) | (__nm_blt(__nm_bsub(t_1096.clone(), t_1094.clone()), t_1095.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1097 = (((__nm_btos(t_1094.clone())) as u64)).wrapping_add(((__nm_btos(t_1095.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1094.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1097)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1098 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1094)) as u64), ((__nm_btos(t_1095)) as u64));
t_1099 = Big::S(9i64);
t_1100 = Big::S(4i64);
t_1101 = __nm_bofu(((__nm_sblen(&*{t_1098.clone()})) as u128));
if (((__nm_blt(t_1099.clone(), Big::S(0i64))) | (((__nm_blt(t_1100.clone(), Big::S(0i64))) | (((__nm_blt(t_1101.clone(), t_1099.clone())) | (__nm_blt(__nm_bsub(t_1101.clone(), t_1099.clone()), t_1100.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1102 = (((__nm_btos(t_1099.clone())) as u64)).wrapping_add(((__nm_btos(t_1100.clone())) as u64));
if ((((((__nm_sbound(&*{t_1098.clone()}, ((__nm_btos(t_1099.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1098.clone()}, t_1102)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1103 = __nm_sslice(&*{t_1098}, ((__nm_btos(t_1099)) as u64), ((__nm_btos(t_1100)) as u64));
t_1104 = __nm_cat(t_1093, &*{t_1103});
t_1105 = Big::S(9i64);
t_1106 = Big::S(36i64);
t_1107 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1105.clone(), Big::S(0i64))) | (((__nm_blt(t_1106.clone(), Big::S(0i64))) | (((__nm_blt(t_1107.clone(), t_1105.clone())) | (__nm_blt(__nm_bsub(t_1107.clone(), t_1105.clone()), t_1106.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1108 = (((__nm_btos(t_1105.clone())) as u64)).wrapping_add(((__nm_btos(t_1106.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1105.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1108)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1109 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1105)) as u64), ((__nm_btos(t_1106)) as u64));
t_1110 = Big::S(14i64);
t_1111 = Big::S(4i64);
t_1112 = __nm_bofu(((__nm_sblen(&*{t_1109.clone()})) as u128));
if (((__nm_blt(t_1110.clone(), Big::S(0i64))) | (((__nm_blt(t_1111.clone(), Big::S(0i64))) | (((__nm_blt(t_1112.clone(), t_1110.clone())) | (__nm_blt(__nm_bsub(t_1112.clone(), t_1110.clone()), t_1111.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1113 = (((__nm_btos(t_1110.clone())) as u64)).wrapping_add(((__nm_btos(t_1111.clone())) as u64));
if ((((((__nm_sbound(&*{t_1109.clone()}, ((__nm_btos(t_1110.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1109.clone()}, t_1113)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1114 = __nm_sslice(&*{t_1109}, ((__nm_btos(t_1110)) as u64), ((__nm_btos(t_1111)) as u64));
t_1115 = __nm_cat(t_1104, &*{t_1114});
t_1116 = Big::S(9i64);
t_1117 = Big::S(36i64);
t_1118 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1116.clone(), Big::S(0i64))) | (((__nm_blt(t_1117.clone(), Big::S(0i64))) | (((__nm_blt(t_1118.clone(), t_1116.clone())) | (__nm_blt(__nm_bsub(t_1118.clone(), t_1116.clone()), t_1117.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1119 = (((__nm_btos(t_1116.clone())) as u64)).wrapping_add(((__nm_btos(t_1117.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1116.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1119)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1120 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1116)) as u64), ((__nm_btos(t_1117)) as u64));
t_1121 = Big::S(19i64);
t_1122 = Big::S(4i64);
t_1123 = __nm_bofu(((__nm_sblen(&*{t_1120.clone()})) as u128));
if (((__nm_blt(t_1121.clone(), Big::S(0i64))) | (((__nm_blt(t_1122.clone(), Big::S(0i64))) | (((__nm_blt(t_1123.clone(), t_1121.clone())) | (__nm_blt(__nm_bsub(t_1123.clone(), t_1121.clone()), t_1122.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1124 = (((__nm_btos(t_1121.clone())) as u64)).wrapping_add(((__nm_btos(t_1122.clone())) as u64));
if ((((((__nm_sbound(&*{t_1120.clone()}, ((__nm_btos(t_1121.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1120.clone()}, t_1124)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1125 = __nm_sslice(&*{t_1120}, ((__nm_btos(t_1121)) as u64), ((__nm_btos(t_1122)) as u64));
t_1126 = __nm_cat(t_1115, &*{t_1125});
t_1127 = Big::S(9i64);
t_1128 = Big::S(36i64);
t_1129 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1127.clone(), Big::S(0i64))) | (((__nm_blt(t_1128.clone(), Big::S(0i64))) | (((__nm_blt(t_1129.clone(), t_1127.clone())) | (__nm_blt(__nm_bsub(t_1129.clone(), t_1127.clone()), t_1128.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1130 = (((__nm_btos(t_1127.clone())) as u64)).wrapping_add(((__nm_btos(t_1128.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1127.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1130)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1131 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1127)) as u64), ((__nm_btos(t_1128)) as u64));
t_1132 = Big::S(24i64);
t_1133 = Big::S(12i64);
t_1134 = __nm_bofu(((__nm_sblen(&*{t_1131.clone()})) as u128));
if (((__nm_blt(t_1132.clone(), Big::S(0i64))) | (((__nm_blt(t_1133.clone(), Big::S(0i64))) | (((__nm_blt(t_1134.clone(), t_1132.clone())) | (__nm_blt(__nm_bsub(t_1134.clone(), t_1132.clone()), t_1133.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1135 = (((__nm_btos(t_1132.clone())) as u64)).wrapping_add(((__nm_btos(t_1133.clone())) as u64));
if ((((((__nm_sbound(&*{t_1131.clone()}, ((__nm_btos(t_1132.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1131.clone()}, t_1135)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1136 = __nm_sslice(&*{t_1131}, ((__nm_btos(t_1132)) as u64), ((__nm_btos(t_1133)) as u64));
t_1137 = __nm_cat(t_1126, &*{t_1136});
t_1138 = k_std_str_lower_ascii_e68674d5(t_1137);
t_1139 = Big::S(12i64);
t_1140 = Big::S(4i64);
t_1141 = __nm_bofu(((__nm_sblen(&*{t_1138.clone()})) as u128));
if (((__nm_blt(t_1139.clone(), Big::S(0i64))) | (((__nm_blt(t_1140.clone(), Big::S(0i64))) | (((__nm_blt(t_1141.clone(), t_1139.clone())) | (__nm_blt(__nm_bsub(t_1141.clone(), t_1139.clone()), t_1140.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1142 = (((__nm_btos(t_1139.clone())) as u64)).wrapping_add(((__nm_btos(t_1140.clone())) as u64));
if ((((((__nm_sbound(&*{t_1138.clone()}, ((__nm_btos(t_1139.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1138.clone()}, t_1142)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1143 = __nm_sslice(&*{t_1138}, ((__nm_btos(t_1139)) as u64), ((__nm_btos(t_1140)) as u64));
t_1144 = __nm_cat(t_1083, &*{t_1143});
t_1145 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_1146 = __nm_cat(t_1144, &*{t_1145});
t_1147 = Big::S(9i64);
t_1148 = Big::S(36i64);
t_1149 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1147.clone(), Big::S(0i64))) | (((__nm_blt(t_1148.clone(), Big::S(0i64))) | (((__nm_blt(t_1149.clone(), t_1147.clone())) | (__nm_blt(__nm_bsub(t_1149.clone(), t_1147.clone()), t_1148.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1150 = (((__nm_btos(t_1147.clone())) as u64)).wrapping_add(((__nm_btos(t_1148.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1147.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1150)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1151 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1147)) as u64), ((__nm_btos(t_1148)) as u64));
t_1152 = Big::S(0i64);
t_1153 = Big::S(8i64);
t_1154 = __nm_bofu(((__nm_sblen(&*{t_1151.clone()})) as u128));
if (((__nm_blt(t_1152.clone(), Big::S(0i64))) | (((__nm_blt(t_1153.clone(), Big::S(0i64))) | (((__nm_blt(t_1154.clone(), t_1152.clone())) | (__nm_blt(__nm_bsub(t_1154.clone(), t_1152.clone()), t_1153.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1155 = (((__nm_btos(t_1152.clone())) as u64)).wrapping_add(((__nm_btos(t_1153.clone())) as u64));
if ((((((__nm_sbound(&*{t_1151.clone()}, ((__nm_btos(t_1152.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1151.clone()}, t_1155)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1156 = __nm_sslice(&*{t_1151}, ((__nm_btos(t_1152)) as u64), ((__nm_btos(t_1153)) as u64));
t_1157 = Big::S(9i64);
t_1158 = Big::S(36i64);
t_1159 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1157.clone(), Big::S(0i64))) | (((__nm_blt(t_1158.clone(), Big::S(0i64))) | (((__nm_blt(t_1159.clone(), t_1157.clone())) | (__nm_blt(__nm_bsub(t_1159.clone(), t_1157.clone()), t_1158.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1160 = (((__nm_btos(t_1157.clone())) as u64)).wrapping_add(((__nm_btos(t_1158.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1157.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1160)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1161 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1157)) as u64), ((__nm_btos(t_1158)) as u64));
t_1162 = Big::S(9i64);
t_1163 = Big::S(4i64);
t_1164 = __nm_bofu(((__nm_sblen(&*{t_1161.clone()})) as u128));
if (((__nm_blt(t_1162.clone(), Big::S(0i64))) | (((__nm_blt(t_1163.clone(), Big::S(0i64))) | (((__nm_blt(t_1164.clone(), t_1162.clone())) | (__nm_blt(__nm_bsub(t_1164.clone(), t_1162.clone()), t_1163.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1165 = (((__nm_btos(t_1162.clone())) as u64)).wrapping_add(((__nm_btos(t_1163.clone())) as u64));
if ((((((__nm_sbound(&*{t_1161.clone()}, ((__nm_btos(t_1162.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1161.clone()}, t_1165)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1166 = __nm_sslice(&*{t_1161}, ((__nm_btos(t_1162)) as u64), ((__nm_btos(t_1163)) as u64));
t_1167 = __nm_cat(t_1156, &*{t_1166});
t_1168 = Big::S(9i64);
t_1169 = Big::S(36i64);
t_1170 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1168.clone(), Big::S(0i64))) | (((__nm_blt(t_1169.clone(), Big::S(0i64))) | (((__nm_blt(t_1170.clone(), t_1168.clone())) | (__nm_blt(__nm_bsub(t_1170.clone(), t_1168.clone()), t_1169.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1171 = (((__nm_btos(t_1168.clone())) as u64)).wrapping_add(((__nm_btos(t_1169.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1168.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1171)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1172 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1168)) as u64), ((__nm_btos(t_1169)) as u64));
t_1173 = Big::S(14i64);
t_1174 = Big::S(4i64);
t_1175 = __nm_bofu(((__nm_sblen(&*{t_1172.clone()})) as u128));
if (((__nm_blt(t_1173.clone(), Big::S(0i64))) | (((__nm_blt(t_1174.clone(), Big::S(0i64))) | (((__nm_blt(t_1175.clone(), t_1173.clone())) | (__nm_blt(__nm_bsub(t_1175.clone(), t_1173.clone()), t_1174.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1176 = (((__nm_btos(t_1173.clone())) as u64)).wrapping_add(((__nm_btos(t_1174.clone())) as u64));
if ((((((__nm_sbound(&*{t_1172.clone()}, ((__nm_btos(t_1173.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1172.clone()}, t_1176)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1177 = __nm_sslice(&*{t_1172}, ((__nm_btos(t_1173)) as u64), ((__nm_btos(t_1174)) as u64));
t_1178 = __nm_cat(t_1167, &*{t_1177});
t_1179 = Big::S(9i64);
t_1180 = Big::S(36i64);
t_1181 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1179.clone(), Big::S(0i64))) | (((__nm_blt(t_1180.clone(), Big::S(0i64))) | (((__nm_blt(t_1181.clone(), t_1179.clone())) | (__nm_blt(__nm_bsub(t_1181.clone(), t_1179.clone()), t_1180.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1182 = (((__nm_btos(t_1179.clone())) as u64)).wrapping_add(((__nm_btos(t_1180.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1179.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1182)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1183 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1179)) as u64), ((__nm_btos(t_1180)) as u64));
t_1184 = Big::S(19i64);
t_1185 = Big::S(4i64);
t_1186 = __nm_bofu(((__nm_sblen(&*{t_1183.clone()})) as u128));
if (((__nm_blt(t_1184.clone(), Big::S(0i64))) | (((__nm_blt(t_1185.clone(), Big::S(0i64))) | (((__nm_blt(t_1186.clone(), t_1184.clone())) | (__nm_blt(__nm_bsub(t_1186.clone(), t_1184.clone()), t_1185.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1187 = (((__nm_btos(t_1184.clone())) as u64)).wrapping_add(((__nm_btos(t_1185.clone())) as u64));
if ((((((__nm_sbound(&*{t_1183.clone()}, ((__nm_btos(t_1184.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1183.clone()}, t_1187)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1188 = __nm_sslice(&*{t_1183}, ((__nm_btos(t_1184)) as u64), ((__nm_btos(t_1185)) as u64));
t_1189 = __nm_cat(t_1178, &*{t_1188});
t_1190 = Big::S(9i64);
t_1191 = Big::S(36i64);
t_1192 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1190.clone(), Big::S(0i64))) | (((__nm_blt(t_1191.clone(), Big::S(0i64))) | (((__nm_blt(t_1192.clone(), t_1190.clone())) | (__nm_blt(__nm_bsub(t_1192.clone(), t_1190.clone()), t_1191.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1193 = (((__nm_btos(t_1190.clone())) as u64)).wrapping_add(((__nm_btos(t_1191.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1190.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1193)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1194 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1190)) as u64), ((__nm_btos(t_1191)) as u64));
t_1195 = Big::S(24i64);
t_1196 = Big::S(12i64);
t_1197 = __nm_bofu(((__nm_sblen(&*{t_1194.clone()})) as u128));
if (((__nm_blt(t_1195.clone(), Big::S(0i64))) | (((__nm_blt(t_1196.clone(), Big::S(0i64))) | (((__nm_blt(t_1197.clone(), t_1195.clone())) | (__nm_blt(__nm_bsub(t_1197.clone(), t_1195.clone()), t_1196.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1198 = (((__nm_btos(t_1195.clone())) as u64)).wrapping_add(((__nm_btos(t_1196.clone())) as u64));
if ((((((__nm_sbound(&*{t_1194.clone()}, ((__nm_btos(t_1195.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1194.clone()}, t_1198)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1199 = __nm_sslice(&*{t_1194}, ((__nm_btos(t_1195)) as u64), ((__nm_btos(t_1196)) as u64));
t_1200 = __nm_cat(t_1189, &*{t_1199});
t_1201 = k_std_str_lower_ascii_e68674d5(t_1200);
t_1202 = Big::S(16i64);
t_1203 = Big::S(4i64);
t_1204 = __nm_bofu(((__nm_sblen(&*{t_1201.clone()})) as u128));
if (((__nm_blt(t_1202.clone(), Big::S(0i64))) | (((__nm_blt(t_1203.clone(), Big::S(0i64))) | (((__nm_blt(t_1204.clone(), t_1202.clone())) | (__nm_blt(__nm_bsub(t_1204.clone(), t_1202.clone()), t_1203.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1205 = (((__nm_btos(t_1202.clone())) as u64)).wrapping_add(((__nm_btos(t_1203.clone())) as u64));
if ((((((__nm_sbound(&*{t_1201.clone()}, ((__nm_btos(t_1202.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1201.clone()}, t_1205)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1206 = __nm_sslice(&*{t_1201}, ((__nm_btos(t_1202)) as u64), ((__nm_btos(t_1203)) as u64));
t_1207 = __nm_cat(t_1146, &*{t_1206});
t_1208 = k_strata_substrate_subscribe_Selector_from_db4326ae_k94589286();
t_1209 = __nm_cat(t_1207, &*{t_1208});
t_1210 = Big::S(9i64);
t_1211 = Big::S(36i64);
t_1212 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1210.clone(), Big::S(0i64))) | (((__nm_blt(t_1211.clone(), Big::S(0i64))) | (((__nm_blt(t_1212.clone(), t_1210.clone())) | (__nm_blt(__nm_bsub(t_1212.clone(), t_1210.clone()), t_1211.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1213 = (((__nm_btos(t_1210.clone())) as u64)).wrapping_add(((__nm_btos(t_1211.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1210.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1213)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1214 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1210)) as u64), ((__nm_btos(t_1211)) as u64));
t_1215 = Big::S(0i64);
t_1216 = Big::S(8i64);
t_1217 = __nm_bofu(((__nm_sblen(&*{t_1214.clone()})) as u128));
if (((__nm_blt(t_1215.clone(), Big::S(0i64))) | (((__nm_blt(t_1216.clone(), Big::S(0i64))) | (((__nm_blt(t_1217.clone(), t_1215.clone())) | (__nm_blt(__nm_bsub(t_1217.clone(), t_1215.clone()), t_1216.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1218 = (((__nm_btos(t_1215.clone())) as u64)).wrapping_add(((__nm_btos(t_1216.clone())) as u64));
if ((((((__nm_sbound(&*{t_1214.clone()}, ((__nm_btos(t_1215.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1214.clone()}, t_1218)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1219 = __nm_sslice(&*{t_1214}, ((__nm_btos(t_1215)) as u64), ((__nm_btos(t_1216)) as u64));
t_1220 = Big::S(9i64);
t_1221 = Big::S(36i64);
t_1222 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1220.clone(), Big::S(0i64))) | (((__nm_blt(t_1221.clone(), Big::S(0i64))) | (((__nm_blt(t_1222.clone(), t_1220.clone())) | (__nm_blt(__nm_bsub(t_1222.clone(), t_1220.clone()), t_1221.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1223 = (((__nm_btos(t_1220.clone())) as u64)).wrapping_add(((__nm_btos(t_1221.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1220.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1223)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1224 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1220)) as u64), ((__nm_btos(t_1221)) as u64));
t_1225 = Big::S(9i64);
t_1226 = Big::S(4i64);
t_1227 = __nm_bofu(((__nm_sblen(&*{t_1224.clone()})) as u128));
if (((__nm_blt(t_1225.clone(), Big::S(0i64))) | (((__nm_blt(t_1226.clone(), Big::S(0i64))) | (((__nm_blt(t_1227.clone(), t_1225.clone())) | (__nm_blt(__nm_bsub(t_1227.clone(), t_1225.clone()), t_1226.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1228 = (((__nm_btos(t_1225.clone())) as u64)).wrapping_add(((__nm_btos(t_1226.clone())) as u64));
if ((((((__nm_sbound(&*{t_1224.clone()}, ((__nm_btos(t_1225.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1224.clone()}, t_1228)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1229 = __nm_sslice(&*{t_1224}, ((__nm_btos(t_1225)) as u64), ((__nm_btos(t_1226)) as u64));
t_1230 = __nm_cat(t_1219, &*{t_1229});
t_1231 = Big::S(9i64);
t_1232 = Big::S(36i64);
t_1233 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1231.clone(), Big::S(0i64))) | (((__nm_blt(t_1232.clone(), Big::S(0i64))) | (((__nm_blt(t_1233.clone(), t_1231.clone())) | (__nm_blt(__nm_bsub(t_1233.clone(), t_1231.clone()), t_1232.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1234 = (((__nm_btos(t_1231.clone())) as u64)).wrapping_add(((__nm_btos(t_1232.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1231.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1234)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1235 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1231)) as u64), ((__nm_btos(t_1232)) as u64));
t_1236 = Big::S(14i64);
t_1237 = Big::S(4i64);
t_1238 = __nm_bofu(((__nm_sblen(&*{t_1235.clone()})) as u128));
if (((__nm_blt(t_1236.clone(), Big::S(0i64))) | (((__nm_blt(t_1237.clone(), Big::S(0i64))) | (((__nm_blt(t_1238.clone(), t_1236.clone())) | (__nm_blt(__nm_bsub(t_1238.clone(), t_1236.clone()), t_1237.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1239 = (((__nm_btos(t_1236.clone())) as u64)).wrapping_add(((__nm_btos(t_1237.clone())) as u64));
if ((((((__nm_sbound(&*{t_1235.clone()}, ((__nm_btos(t_1236.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1235.clone()}, t_1239)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1240 = __nm_sslice(&*{t_1235}, ((__nm_btos(t_1236)) as u64), ((__nm_btos(t_1237)) as u64));
t_1241 = __nm_cat(t_1230, &*{t_1240});
t_1242 = Big::S(9i64);
t_1243 = Big::S(36i64);
t_1244 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1242.clone(), Big::S(0i64))) | (((__nm_blt(t_1243.clone(), Big::S(0i64))) | (((__nm_blt(t_1244.clone(), t_1242.clone())) | (__nm_blt(__nm_bsub(t_1244.clone(), t_1242.clone()), t_1243.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1245 = (((__nm_btos(t_1242.clone())) as u64)).wrapping_add(((__nm_btos(t_1243.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1242.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1245)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1246 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1242)) as u64), ((__nm_btos(t_1243)) as u64));
t_1247 = Big::S(19i64);
t_1248 = Big::S(4i64);
t_1249 = __nm_bofu(((__nm_sblen(&*{t_1246.clone()})) as u128));
if (((__nm_blt(t_1247.clone(), Big::S(0i64))) | (((__nm_blt(t_1248.clone(), Big::S(0i64))) | (((__nm_blt(t_1249.clone(), t_1247.clone())) | (__nm_blt(__nm_bsub(t_1249.clone(), t_1247.clone()), t_1248.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1250 = (((__nm_btos(t_1247.clone())) as u64)).wrapping_add(((__nm_btos(t_1248.clone())) as u64));
if ((((((__nm_sbound(&*{t_1246.clone()}, ((__nm_btos(t_1247.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1246.clone()}, t_1250)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1251 = __nm_sslice(&*{t_1246}, ((__nm_btos(t_1247)) as u64), ((__nm_btos(t_1248)) as u64));
t_1252 = __nm_cat(t_1241, &*{t_1251});
t_1253 = Big::S(9i64);
t_1254 = Big::S(36i64);
t_1255 = __nm_bofu(((__nm_sblen(&*{t_11.clone()})) as u128));
if (((__nm_blt(t_1253.clone(), Big::S(0i64))) | (((__nm_blt(t_1254.clone(), Big::S(0i64))) | (((__nm_blt(t_1255.clone(), t_1253.clone())) | (__nm_blt(__nm_bsub(t_1255.clone(), t_1253.clone()), t_1254.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1256 = (((__nm_btos(t_1253.clone())) as u64)).wrapping_add(((__nm_btos(t_1254.clone())) as u64));
if ((((((__nm_sbound(&*{t_11.clone()}, ((__nm_btos(t_1253.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_11.clone()}, t_1256)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1257 = __nm_sslice(&*{t_11.clone()}, ((__nm_btos(t_1253)) as u64), ((__nm_btos(t_1254)) as u64));
t_1258 = Big::S(24i64);
t_1259 = Big::S(12i64);
t_1260 = __nm_bofu(((__nm_sblen(&*{t_1257.clone()})) as u128));
if (((__nm_blt(t_1258.clone(), Big::S(0i64))) | (((__nm_blt(t_1259.clone(), Big::S(0i64))) | (((__nm_blt(t_1260.clone(), t_1258.clone())) | (__nm_blt(__nm_bsub(t_1260.clone(), t_1258.clone()), t_1259.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1261 = (((__nm_btos(t_1258.clone())) as u64)).wrapping_add(((__nm_btos(t_1259.clone())) as u64));
if ((((((__nm_sbound(&*{t_1257.clone()}, ((__nm_btos(t_1258.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1257.clone()}, t_1261)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1262 = __nm_sslice(&*{t_1257}, ((__nm_btos(t_1258)) as u64), ((__nm_btos(t_1259)) as u64));
t_1263 = __nm_cat(t_1252, &*{t_1262});
t_1264 = k_std_str_lower_ascii_e68674d5(t_1263);
t_1265 = Big::S(20i64);
t_1266 = Big::S(12i64);
t_1267 = __nm_bofu(((__nm_sblen(&*{t_1264.clone()})) as u128));
if (((__nm_blt(t_1265.clone(), Big::S(0i64))) | (((__nm_blt(t_1266.clone(), Big::S(0i64))) | (((__nm_blt(t_1267.clone(), t_1265.clone())) | (__nm_blt(__nm_bsub(t_1267.clone(), t_1265.clone()), t_1266.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1268 = (((__nm_btos(t_1265.clone())) as u64)).wrapping_add(((__nm_btos(t_1266.clone())) as u64));
if ((((((__nm_sbound(&*{t_1264.clone()}, ((__nm_btos(t_1265.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1264.clone()}, t_1268)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1269 = __nm_sslice(&*{t_1264}, ((__nm_btos(t_1265)) as u64), ((__nm_btos(t_1266)) as u64));
t_1270 = __nm_cat(t_1209, &*{t_1269});
r_1271 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1270)) };
} else {
r_1271 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
r_1272 = r_1271;
} else {
r_1272 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
r_1273 = r_1272;
} else {
r_1273 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
r_1274 = r_1273;
} else {
r_1274 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
r_1275 = r_1274;
}
r_1276 = r_1275;
}
r_1277 = r_1276;
}
r_1278 = r_1277;
} else {
r_1278 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
}
{ let __nm_s = r_1278;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_1279 = k_strata_kernel_debug_str_366768f8(t_11);
t_1280 = k_strata_substrate_subscribe_Selector_from_db4326ae_k13f4840a();
t_1281 = __nm_cat(t_1279, &*{t_1280});
r_1285 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C1(t_1281)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1282 = __f0;
t_1283 = Tstrata_types_Uuid { f_0: v_1282 };
t_1284 = Tstrata_types_SegmentId { f_0: t_1283 };
r_1285 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C0(t_1284)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1285;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d3421c51::C0(__f0) => {
v_1286 = __f0;
t_1287 = { let mut __t = v_15; let __v = v_1286; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1289 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_1287)) };
}
__nm_Tstrata_types_Result_d3421c51::C1(__f0) => {
v_1288 = __f0;
r_1289 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1288)) };
}
_ => {
__nm_trap();
}
}
}
r_1291 = r_1289;
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
v_1290 = __f0;
r_1291 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1290)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_1291;
t_12 = (t_12).wrapping_add(1u64);
}
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
v_1292 = __f0;
t_1293 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_1294 = k_std_set_of_array_5d69e94c_u(t_1293, v_1292);
t_1295 = k_std_set_elements_401a9c15(t_1294);
t_1296 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C1(t_1295)) };
r_1298 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_1296)) };
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
v_1297 = __f0;
r_1298 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(v_1297)) };
}
_ => {
__nm_trap();
}
}
}
r_1299 = r_1298;
}
r_1300 = r_1299;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1300;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_31c6ac90::C0(__f0) => {
v_1301 = __f0;
{ let __nm_s = cp_1302;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1333 = k_strata_substrate_subscribe_Selector_from_db4326ae_k974da5cc();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1303 = __f0;
t_1304 = __nm_bofu((((v_1303.len() as u64)) as u128));
t_1305 = Big::S(0i64);
t_1306 = __nm_beq(t_1304, t_1305);
if (t_1306) != 0 {
r_1332 = k_strata_substrate_subscribe_Selector_from_db4326ae_kb869e67e();
} else {
t_1307 = k_strata_substrate_subscribe_Selector_from_db4326ae_kd9ec9eae();
t_1308 = t_1307;
t_1310 = 0u64;
t_1311 = (v_1303.len() as u64);
'l_L_1312: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1310) >= (t_1311)) as u8)) != 0 {
break 'l_L_1312;
} else {
}
t_1309 = v_1303[__nm_ix(t_1310)].clone();
{ let __nm_s = t_1308;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
v_1313 = __f0;
t_1314 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(t_1309);
{ let __nm_s = t_1314;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
v_1315 = __f0;
r_1318 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C0(v_1315)) };
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
v_1316 = __f0;
t_1317 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1316);
r_1318 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(t_1317)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1318;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
v_1319 = __f0;
t_1320 = { let mut __t = v_1313; let __v = v_1319; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1322 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_1320)) };
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
v_1321 = __f0;
r_1322 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1321)) };
}
_ => {
__nm_trap();
}
}
}
r_1324 = r_1322;
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
v_1323 = __f0;
r_1324 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1323)) };
}
_ => {
__nm_trap();
}
}
}
t_1308 = r_1324;
t_1310 = (t_1310).wrapping_add(1u64);
}
{ let __nm_s = t_1308;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
v_1325 = __f0;
t_1326 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_1327 = k_std_set_of_array_e20b57f9_u(t_1326, v_1325);
t_1328 = k_std_set_elements_107799d0(t_1327);
t_1329 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C1(t_1328)) };
r_1331 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_1329)) };
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
v_1330 = __f0;
r_1331 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(v_1330)) };
}
_ => {
__nm_trap();
}
}
}
r_1332 = r_1331;
}
r_1333 = r_1332;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1333;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35f0b83f::C0(__f0) => {
v_1334 = __f0;
{ let __nm_s = cp_1335;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1362 = k_strata_substrate_subscribe_Selector_from_db4326ae_k6c0cef13();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1336 = __f0;
t_1337 = k_strata_substrate_subscribe_Selector_from_db4326ae_k6a0198c4();
t_1338 = t_1337;
t_1340 = 0u64;
t_1341 = (v_1336.len() as u64);
'l_L_1342: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1340) >= (t_1341)) as u8)) != 0 {
break 'l_L_1342;
} else {
}
t_1339 = v_1336[__nm_ix(t_1340)].clone();
{ let __nm_s = t_1338;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
v_1343 = __f0;
t_1344 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_1339);
{ let __nm_s = t_1344;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_1345 = __f0;
r_1348 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C0(v_1345)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_1346 = __f0;
t_1347 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1346);
r_1348 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(t_1347)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1348;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
v_1349 = __f0;
t_1350 = { let mut __t = v_1343; let __v = v_1349; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1352 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_1350)) };
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
v_1351 = __f0;
r_1352 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1351)) };
}
_ => {
__nm_trap();
}
}
}
r_1354 = r_1352;
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
v_1353 = __f0;
r_1354 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1353)) };
}
_ => {
__nm_trap();
}
}
}
t_1338 = r_1354;
t_1340 = (t_1340).wrapping_add(1u64);
}
{ let __nm_s = t_1338;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
v_1355 = __f0;
t_1356 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1357 = k_std_set_of_array_d9fc5f50_u(t_1356, v_1355);
t_1358 = k_std_set_elements_f0e6db89(t_1357);
t_1359 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C1(t_1358)) };
r_1361 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_1359)) };
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
v_1360 = __f0;
r_1361 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C1(v_1360)) };
}
_ => {
__nm_trap();
}
}
}
r_1362 = r_1361;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1362;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b7cb754b::C0(__f0) => {
v_1363 = __f0;
{ let __nm_s = cp_1364;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1429 = k_strata_substrate_subscribe_Selector_from_db4326ae_k687aba31();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1365 = __f0;
t_1366 = k_strata_substrate_subscribe_Selector_from_db4326ae_k270f9094();
t_1367 = t_1366;
t_1369 = 0u64;
t_1370 = (v_1365.len() as u64);
'l_L_1371: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1369) >= (t_1370)) as u8)) != 0 {
break 'l_L_1371;
} else {
}
t_1368 = v_1365[__nm_ix(t_1369)].clone();
{ let __nm_s = t_1367;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
v_1372 = __f0;
t_1373 = k_strata_kernel_model_EventKind_new_6678b2bb(t_1368.clone());
{ let __nm_s = t_1373;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e73f096c::C0(__f0) => {
v_1374 = __f0;
t_1375 = k_strata_substrate_subscribe_Selector_from_db4326ae_ka11e0322();
t_1376 = k_std_str_starts_with_27c40306_u(t_1368.clone(), t_1375);
if (t_1376) != 0 {
t_1377 = k_strata_substrate_subscribe_Selector_from_db4326ae_k9af2bcfc();
t_1378 = k_strata_kernel_debug_str_366768f8(t_1368);
t_1379 = __nm_cat(t_1377, &*{t_1378});
t_1380 = k_strata_substrate_subscribe_Selector_from_db4326ae_kbdef596e();
t_1381 = __nm_cat(t_1379, &*{t_1380});
r_1408 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1381)) };
} else {
t_1384 = { let __c0 = t_1368.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_1382(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_1385 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1386 = k_std_array_any_2cbde623_u(t_1384, t_1385);
if (t_1386) != 0 {
r_1407 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C0(v_1374)) };
} else {
t_1387 = k_strata_substrate_subscribe_Selector_from_db4326ae_k9af2bcfc();
t_1388 = k_strata_kernel_debug_str_366768f8(t_1368);
t_1389 = __nm_cat(t_1387, &*{t_1388});
t_1390 = k_strata_substrate_subscribe_Selector_from_db4326ae_kaf8c672a();
t_1391 = __nm_cat(t_1389, &*{t_1390});
t_1392 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1393 = k_strata_substrate_subscribe_Selector_from_db4326ae_k052ec99c();
t_1394 = t_1393;
t_1396 = 0u64;
t_1397 = (t_1392.len() as u64);
'l_L_1398: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1396) >= (t_1397)) as u8)) != 0 {
break 'l_L_1398;
} else {
}
t_1395 = t_1392[__nm_ix(t_1396)].clone();
{ let __nm_s = t_1394;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1403 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1395)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1399 = __f0;
t_1400 = k_strata_substrate_subscribe_Selector_from_db4326ae_kdf313dee();
t_1401 = __nm_cat(v_1399, &*{t_1400});
t_1402 = __nm_cat(t_1401, &*{t_1395});
r_1403 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1402)) };
}
_ => {
__nm_trap();
}
}
}
t_1394 = r_1403;
t_1396 = (t_1396).wrapping_add(1u64);
}
{ let __nm_s = t_1394;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1405 = k_strata_substrate_subscribe_Selector_from_db4326ae_k23099283();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1404 = __f0;
r_1405 = v_1404;
}
_ => {
__nm_trap();
}
}
}
t_1406 = __nm_cat(t_1391, &*{r_1405});
r_1407 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1406)) };
}
r_1408 = r_1407;
}
r_1415 = r_1408;
}
__nm_Tstrata_types_Result_e73f096c::C1(__f0) => {
v_1409 = __f0;
t_1410 = k_strata_kernel_debug_str_366768f8(t_1368);
t_1411 = k_strata_substrate_subscribe_Selector_from_db4326ae_ke2dc43ab();
t_1412 = __nm_cat(t_1410, &*{t_1411});
t_1413 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1409);
t_1414 = __nm_cat(t_1412, &*{t_1413});
r_1415 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1414)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1415;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e510a056::C0(__f0) => {
v_1416 = __f0;
t_1417 = { let mut __t = v_1372; let __v = v_1416; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1419 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_1417)) };
}
__nm_Tstrata_types_Result_e510a056::C1(__f0) => {
v_1418 = __f0;
r_1419 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C1(v_1418)) };
}
_ => {
__nm_trap();
}
}
}
r_1421 = r_1419;
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
v_1420 = __f0;
r_1421 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C1(v_1420)) };
}
_ => {
__nm_trap();
}
}
}
t_1367 = r_1421;
t_1369 = (t_1369).wrapping_add(1u64);
}
{ let __nm_s = t_1367;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
v_1422 = __f0;
t_1423 = { (Arc::new(move |_a0: Tstrata_types_EventKind| -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering> { k_strata_types_EventKind_cmp_9d83016f(_a0) }) as Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>) };
t_1424 = k_std_set_of_array_3ee1c7aa_u(t_1423, v_1422);
t_1425 = k_std_set_elements_0b8e40ca(t_1424);
t_1426 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C1(t_1425)) };
r_1428 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_1426)) };
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
v_1427 = __f0;
r_1428 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C1(v_1427)) };
}
_ => {
__nm_trap();
}
}
}
r_1429 = r_1428;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1429;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c0ed982e::C0(__f0) => {
v_1430 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1460 = k_strata_substrate_subscribe_Selector_from_db4326ae_k3eef6beb();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1431 = __f0;
t_1432 = k_strata_substrate_subscribe_Selector_from_db4326ae_k3a1c50c7();
t_1433 = t_1432;
t_1435 = 0u64;
t_1436 = (v_1431.len() as u64);
'l_L_1437: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1435) >= (t_1436)) as u8)) != 0 {
break 'l_L_1437;
} else {
}
t_1434 = v_1431[__nm_ix(t_1435)].clone();
{ let __nm_s = t_1433;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_1438 = __f0;
t_1439 = k_std_str_char_len_96e96389(t_1434.clone());
t_1440 = Big::S(0i64);
t_1441 = __nm_beq(t_1439, t_1440);
t_1442 = Big::S(96i64);
t_1443 = k_std_str_char_len_96e96389(t_1434.clone());
t_1444 = __nm_blt(t_1442, t_1443);
t_1445 = ((t_1441) | (t_1444));
if (t_1445) != 0 {
r_1446 = k_strata_substrate_subscribe_Selector_from_db4326ae_kf934bb16();
} else {
r_1446 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1434)) };
}
{ let __nm_s = r_1446;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1447 = __f0;
t_1448 = { let mut __t = v_1438; let __v = v_1447; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1450 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_1448)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1449 = __f0;
r_1450 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1449)) };
}
_ => {
__nm_trap();
}
}
}
r_1452 = r_1450;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_1451 = __f0;
r_1452 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1451)) };
}
_ => {
__nm_trap();
}
}
}
t_1433 = r_1452;
t_1435 = (t_1435).wrapping_add(1u64);
}
{ let __nm_s = t_1433;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_1453 = __f0;
t_1454 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1455 = k_std_set_of_array_7ceb5b19_u(t_1454, v_1453);
t_1456 = k_std_set_elements_d9bfcab4(t_1455);
t_1457 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_1456)) };
r_1459 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_1457)) };
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_1458 = __f0;
r_1459 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C1(v_1458)) };
}
_ => {
__nm_trap();
}
}
}
r_1460 = r_1459;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1460;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ec18d034::C0(__f0) => {
v_1461 = __f0;
t_1462 = Tstrata_types_Selector { f_0: v_1363, f_1: v_1430, f_2: v_1301, f_3: v_1334, f_4: v_1461 };
r_1464 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C0(t_1462)) };
}
__nm_Tstrata_types_Result_ec18d034::C1(__f0) => {
v_1463 = __f0;
r_1464 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1463)) };
}
_ => {
__nm_trap();
}
}
}
r_1466 = r_1464;
}
__nm_Tstrata_types_Result_c0ed982e::C1(__f0) => {
v_1465 = __f0;
r_1466 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1465)) };
}
_ => {
__nm_trap();
}
}
}
r_1468 = r_1466;
}
__nm_Tstrata_types_Result_b7cb754b::C1(__f0) => {
v_1467 = __f0;
r_1468 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1467)) };
}
_ => {
__nm_trap();
}
}
}
r_1470 = r_1468;
}
__nm_Tstrata_types_Result_35f0b83f::C1(__f0) => {
v_1469 = __f0;
r_1470 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1469)) };
}
_ => {
__nm_trap();
}
}
}
r_1472 = r_1470;
}
__nm_Tstrata_types_Result_31c6ac90::C1(__f0) => {
v_1471 = __f0;
r_1472 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1471)) };
}
_ => {
__nm_trap();
}
}
}
return r_1472;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_426(mut a0: u8) -> u8 {
let mut t_427: Big = Big::default();
let mut t_428: Big = Big::default();
let mut t_429: u8 = 0u8;
let mut t_430: Big = Big::default();
let mut t_431: Big = Big::default();
let mut t_432: u8 = 0u8;
let mut t_433: u8 = 0u8;
let mut t_434: Big = Big::default();
let mut t_435: Big = Big::default();
let mut t_436: u8 = 0u8;
let mut t_437: Big = Big::default();
let mut t_438: Big = Big::default();
let mut t_439: u8 = 0u8;
let mut t_440: u8 = 0u8;
let mut t_441: u8 = 0u8;
let mut t_442: Big = Big::default();
let mut t_443: Big = Big::default();
let mut t_444: u8 = 0u8;
let mut t_445: Big = Big::default();
let mut t_446: Big = Big::default();
let mut t_447: u8 = 0u8;
let mut t_448: u8 = 0u8;
t_427 = Big::S(48i64);
t_428 = __nm_bofu(((a0) as u128));
t_429 = __nm_ble(t_427, t_428);
t_430 = __nm_bofu(((a0) as u128));
t_431 = Big::S(57i64);
t_432 = __nm_ble(t_430, t_431);
t_433 = ((t_429) & (t_432));
t_434 = Big::S(65i64);
t_435 = __nm_bofu(((a0) as u128));
t_436 = __nm_ble(t_434, t_435);
t_437 = __nm_bofu(((a0) as u128));
t_438 = Big::S(70i64);
t_439 = __nm_ble(t_437, t_438);
t_440 = ((t_436) & (t_439));
t_441 = ((t_433) | (t_440));
t_442 = Big::S(97i64);
t_443 = __nm_bofu(((a0) as u128));
t_444 = __nm_ble(t_442, t_443);
t_445 = __nm_bofu(((a0) as u128));
t_446 = Big::S(102i64);
t_447 = __nm_ble(t_445, t_446);
t_448 = ((t_444) & (t_447));
return ((t_441) | (t_448));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_879(mut a0: u8) -> u8 {
let mut t_880: Big = Big::default();
let mut t_881: Big = Big::default();
let mut t_882: u8 = 0u8;
let mut t_883: Big = Big::default();
let mut t_884: Big = Big::default();
let mut t_885: u8 = 0u8;
let mut t_886: u8 = 0u8;
let mut t_887: Big = Big::default();
let mut t_888: Big = Big::default();
let mut t_889: u8 = 0u8;
let mut t_890: Big = Big::default();
let mut t_891: Big = Big::default();
let mut t_892: u8 = 0u8;
let mut t_893: u8 = 0u8;
let mut t_894: u8 = 0u8;
let mut t_895: Big = Big::default();
let mut t_896: Big = Big::default();
let mut t_897: u8 = 0u8;
let mut t_898: Big = Big::default();
let mut t_899: Big = Big::default();
let mut t_900: u8 = 0u8;
let mut t_901: u8 = 0u8;
t_880 = Big::S(48i64);
t_881 = __nm_bofu(((a0) as u128));
t_882 = __nm_ble(t_880, t_881);
t_883 = __nm_bofu(((a0) as u128));
t_884 = Big::S(57i64);
t_885 = __nm_ble(t_883, t_884);
t_886 = ((t_882) & (t_885));
t_887 = Big::S(65i64);
t_888 = __nm_bofu(((a0) as u128));
t_889 = __nm_ble(t_887, t_888);
t_890 = __nm_bofu(((a0) as u128));
t_891 = Big::S(70i64);
t_892 = __nm_ble(t_890, t_891);
t_893 = ((t_889) & (t_892));
t_894 = ((t_886) | (t_893));
t_895 = Big::S(97i64);
t_896 = __nm_bofu(((a0) as u128));
t_897 = __nm_ble(t_895, t_896);
t_898 = __nm_bofu(((a0) as u128));
t_899 = Big::S(102i64);
t_900 = __nm_ble(t_898, t_899);
t_901 = ((t_897) & (t_900));
return ((t_894) | (t_901));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u(mut a0: Tstd_Option_fc93d43d, mut a1: Tstd_Option_fc93d43d, mut a2: Tstd_Option_fc93d43d, mut a3: Tstd_Option_fc93d43d, mut a4: Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395 {
let mut v_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut t_5: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_38: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_39: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_40: u8 = 0u8;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u64 = 0u64;
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u64 = 0u64;
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: u64 = 0u64;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: u64 = 0u64;
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: u64 = 0u64;
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut r_83: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: u8 = 0u8;
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: u8 = 0u8;
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: u8 = 0u8;
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: u8 = 0u8;
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: Big = Big::default();
let mut t_101: Big = Big::default();
let mut t_102: u8 = 0u8;
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: u8 = 0u8;
let mut t_106: u8 = 0u8;
let mut t_107: Big = Big::default();
let mut t_108: Big = Big::default();
let mut t_109: u8 = 0u8;
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: u8 = 0u8;
let mut t_113: u8 = 0u8;
let mut t_137: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_138: Big = Big::default();
let mut t_139: Big = Big::default();
let mut t_140: Big = Big::default();
let mut t_141: u64 = 0u64;
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Big = Big::default();
let mut t_144: Big = Big::default();
let mut t_145: Big = Big::default();
let mut t_146: u64 = 0u64;
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Big = Big::default();
let mut t_150: Big = Big::default();
let mut t_151: Big = Big::default();
let mut t_152: u64 = 0u64;
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Big = Big::default();
let mut t_156: Big = Big::default();
let mut t_157: Big = Big::default();
let mut t_158: u64 = 0u64;
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Big = Big::default();
let mut t_162: Big = Big::default();
let mut t_163: Big = Big::default();
let mut t_164: u64 = 0u64;
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_168: u8 = 0u8;
let mut t_169: Big = Big::default();
let mut t_170: Big = Big::default();
let mut t_171: Big = Big::default();
let mut t_172: u64 = 0u64;
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Big = Big::default();
let mut t_175: Big = Big::default();
let mut t_176: Big = Big::default();
let mut t_177: u64 = 0u64;
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Big = Big::default();
let mut t_181: Big = Big::default();
let mut t_182: Big = Big::default();
let mut t_183: u64 = 0u64;
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Big = Big::default();
let mut t_187: Big = Big::default();
let mut t_188: Big = Big::default();
let mut t_189: u64 = 0u64;
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Big = Big::default();
let mut t_193: Big = Big::default();
let mut t_194: Big = Big::default();
let mut t_195: u64 = 0u64;
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Big = Big::default();
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: u64 = 0u64;
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Big = Big::default();
let mut t_207: Big = Big::default();
let mut t_208: Big = Big::default();
let mut t_209: u64 = 0u64;
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Big = Big::default();
let mut t_212: Big = Big::default();
let mut t_213: Big = Big::default();
let mut t_214: u64 = 0u64;
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Big = Big::default();
let mut t_218: Big = Big::default();
let mut t_219: Big = Big::default();
let mut t_220: u64 = 0u64;
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Big = Big::default();
let mut t_224: Big = Big::default();
let mut t_225: Big = Big::default();
let mut t_226: u64 = 0u64;
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Big = Big::default();
let mut t_230: Big = Big::default();
let mut t_231: Big = Big::default();
let mut t_232: u64 = 0u64;
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Big = Big::default();
let mut t_237: Big = Big::default();
let mut t_238: Big = Big::default();
let mut t_239: u64 = 0u64;
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Big = Big::default();
let mut t_245: Big = Big::default();
let mut t_246: Big = Big::default();
let mut t_247: u64 = 0u64;
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Big = Big::default();
let mut t_250: Big = Big::default();
let mut t_251: Big = Big::default();
let mut t_252: u64 = 0u64;
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Big = Big::default();
let mut t_256: Big = Big::default();
let mut t_257: Big = Big::default();
let mut t_258: u64 = 0u64;
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Big = Big::default();
let mut t_262: Big = Big::default();
let mut t_263: Big = Big::default();
let mut t_264: u64 = 0u64;
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Big = Big::default();
let mut t_268: Big = Big::default();
let mut t_269: Big = Big::default();
let mut t_270: u64 = 0u64;
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Big = Big::default();
let mut t_275: Big = Big::default();
let mut t_276: Big = Big::default();
let mut t_277: u64 = 0u64;
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Big = Big::default();
let mut t_283: Big = Big::default();
let mut t_284: Big = Big::default();
let mut t_285: u64 = 0u64;
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Big = Big::default();
let mut t_288: Big = Big::default();
let mut t_289: Big = Big::default();
let mut t_290: u64 = 0u64;
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Big = Big::default();
let mut t_294: Big = Big::default();
let mut t_295: Big = Big::default();
let mut t_296: u64 = 0u64;
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Big = Big::default();
let mut t_300: Big = Big::default();
let mut t_301: Big = Big::default();
let mut t_302: u64 = 0u64;
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Big = Big::default();
let mut t_306: Big = Big::default();
let mut t_307: Big = Big::default();
let mut t_308: u64 = 0u64;
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Big = Big::default();
let mut t_313: Big = Big::default();
let mut t_314: Big = Big::default();
let mut t_315: u64 = 0u64;
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Arc<String> = Arc::new(String::new());
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Arc<String> = Arc::new(String::new());
let mut t_320: Big = Big::default();
let mut t_321: Big = Big::default();
let mut t_322: Big = Big::default();
let mut t_323: u64 = 0u64;
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: Big = Big::default();
let mut t_326: Big = Big::default();
let mut t_327: Big = Big::default();
let mut t_328: u64 = 0u64;
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Arc<String> = Arc::new(String::new());
let mut t_331: Big = Big::default();
let mut t_332: Big = Big::default();
let mut t_333: Big = Big::default();
let mut t_334: u64 = 0u64;
let mut t_335: Arc<String> = Arc::new(String::new());
let mut t_336: Arc<String> = Arc::new(String::new());
let mut t_337: Big = Big::default();
let mut t_338: Big = Big::default();
let mut t_339: Big = Big::default();
let mut t_340: u64 = 0u64;
let mut t_341: Arc<String> = Arc::new(String::new());
let mut t_342: Arc<String> = Arc::new(String::new());
let mut t_343: Big = Big::default();
let mut t_344: Big = Big::default();
let mut t_345: Big = Big::default();
let mut t_346: u64 = 0u64;
let mut t_347: Arc<String> = Arc::new(String::new());
let mut t_348: Arc<String> = Arc::new(String::new());
let mut t_349: Arc<String> = Arc::new(String::new());
let mut t_350: Big = Big::default();
let mut t_351: Big = Big::default();
let mut t_352: Big = Big::default();
let mut t_353: u64 = 0u64;
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut r_356: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_357: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_358: Big = Big::default();
let mut t_359: Big = Big::default();
let mut t_360: u8 = 0u8;
let mut t_361: Big = Big::default();
let mut t_362: Big = Big::default();
let mut t_363: u8 = 0u8;
let mut t_364: Big = Big::default();
let mut t_365: Big = Big::default();
let mut t_366: u8 = 0u8;
let mut t_367: Big = Big::default();
let mut t_368: Big = Big::default();
let mut t_369: u8 = 0u8;
let mut t_370: Big = Big::default();
let mut t_371: Big = Big::default();
let mut t_372: u8 = 0u8;
let mut t_373: u8 = 0u8;
let mut t_374: Big = Big::default();
let mut t_375: Big = Big::default();
let mut t_376: Big = Big::default();
let mut t_377: u64 = 0u64;
let mut t_378: Arc<String> = Arc::new(String::new());
let mut t_379: Big = Big::default();
let mut t_380: Big = Big::default();
let mut t_381: u8 = 0u8;
let mut t_382: Big = Big::default();
let mut t_383: Big = Big::default();
let mut t_384: u8 = 0u8;
let mut t_385: Big = Big::default();
let mut t_386: Big = Big::default();
let mut t_387: Big = Big::default();
let mut t_388: u64 = 0u64;
let mut t_389: Arc<String> = Arc::new(String::new());
let mut t_390: Big = Big::default();
let mut t_391: Big = Big::default();
let mut t_392: u8 = 0u8;
let mut t_393: Big = Big::default();
let mut t_394: Big = Big::default();
let mut t_395: u8 = 0u8;
let mut t_396: u8 = 0u8;
let mut t_397: Big = Big::default();
let mut t_398: Big = Big::default();
let mut t_399: Big = Big::default();
let mut t_400: u64 = 0u64;
let mut t_401: Arc<String> = Arc::new(String::new());
let mut t_402: Big = Big::default();
let mut t_403: Big = Big::default();
let mut t_404: u8 = 0u8;
let mut t_405: Big = Big::default();
let mut t_406: Big = Big::default();
let mut t_407: u8 = 0u8;
let mut t_408: u8 = 0u8;
let mut t_409: Big = Big::default();
let mut t_410: Big = Big::default();
let mut t_411: Big = Big::default();
let mut t_412: u64 = 0u64;
let mut t_413: Arc<String> = Arc::new(String::new());
let mut t_414: Big = Big::default();
let mut t_415: Big = Big::default();
let mut t_416: u8 = 0u8;
let mut t_417: Big = Big::default();
let mut t_418: Big = Big::default();
let mut t_419: u8 = 0u8;
let mut t_420: u8 = 0u8;
let mut t_444: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_445: Big = Big::default();
let mut t_446: Big = Big::default();
let mut t_447: Big = Big::default();
let mut t_448: u64 = 0u64;
let mut t_449: Arc<String> = Arc::new(String::new());
let mut t_450: Big = Big::default();
let mut t_451: Big = Big::default();
let mut t_452: Big = Big::default();
let mut t_453: u64 = 0u64;
let mut t_454: Arc<String> = Arc::new(String::new());
let mut t_455: Big = Big::default();
let mut t_456: Big = Big::default();
let mut t_457: Big = Big::default();
let mut t_458: u64 = 0u64;
let mut t_459: Arc<String> = Arc::new(String::new());
let mut t_460: Big = Big::default();
let mut t_461: Big = Big::default();
let mut t_462: Big = Big::default();
let mut t_463: u64 = 0u64;
let mut t_464: Arc<String> = Arc::new(String::new());
let mut t_465: Arc<String> = Arc::new(String::new());
let mut t_466: Big = Big::default();
let mut t_467: Big = Big::default();
let mut t_468: Big = Big::default();
let mut t_469: u64 = 0u64;
let mut t_470: Arc<String> = Arc::new(String::new());
let mut t_471: Big = Big::default();
let mut t_472: Big = Big::default();
let mut t_473: Big = Big::default();
let mut t_474: u64 = 0u64;
let mut t_475: Arc<String> = Arc::new(String::new());
let mut t_476: Arc<String> = Arc::new(String::new());
let mut t_477: Big = Big::default();
let mut t_478: Big = Big::default();
let mut t_479: Big = Big::default();
let mut t_480: u64 = 0u64;
let mut t_481: Arc<String> = Arc::new(String::new());
let mut t_482: Big = Big::default();
let mut t_483: Big = Big::default();
let mut t_484: Big = Big::default();
let mut t_485: u64 = 0u64;
let mut t_486: Arc<String> = Arc::new(String::new());
let mut t_487: Arc<String> = Arc::new(String::new());
let mut t_488: Big = Big::default();
let mut t_489: Big = Big::default();
let mut t_490: Big = Big::default();
let mut t_491: u64 = 0u64;
let mut t_492: Arc<String> = Arc::new(String::new());
let mut t_493: Big = Big::default();
let mut t_494: Big = Big::default();
let mut t_495: Big = Big::default();
let mut t_496: u64 = 0u64;
let mut t_497: Arc<String> = Arc::new(String::new());
let mut t_498: Arc<String> = Arc::new(String::new());
let mut t_499: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_500: u8 = 0u8;
let mut t_501: Big = Big::default();
let mut t_502: Big = Big::default();
let mut t_503: Big = Big::default();
let mut t_504: u64 = 0u64;
let mut t_505: Arc<String> = Arc::new(String::new());
let mut t_506: Big = Big::default();
let mut t_507: Big = Big::default();
let mut t_508: Big = Big::default();
let mut t_509: u64 = 0u64;
let mut t_510: Arc<String> = Arc::new(String::new());
let mut t_511: Big = Big::default();
let mut t_512: Big = Big::default();
let mut t_513: Big = Big::default();
let mut t_514: u64 = 0u64;
let mut t_515: Arc<String> = Arc::new(String::new());
let mut t_516: Big = Big::default();
let mut t_517: Big = Big::default();
let mut t_518: Big = Big::default();
let mut t_519: u64 = 0u64;
let mut t_520: Arc<String> = Arc::new(String::new());
let mut t_521: Arc<String> = Arc::new(String::new());
let mut t_522: Big = Big::default();
let mut t_523: Big = Big::default();
let mut t_524: Big = Big::default();
let mut t_525: u64 = 0u64;
let mut t_526: Arc<String> = Arc::new(String::new());
let mut t_527: Big = Big::default();
let mut t_528: Big = Big::default();
let mut t_529: Big = Big::default();
let mut t_530: u64 = 0u64;
let mut t_531: Arc<String> = Arc::new(String::new());
let mut t_532: Arc<String> = Arc::new(String::new());
let mut t_533: Big = Big::default();
let mut t_534: Big = Big::default();
let mut t_535: Big = Big::default();
let mut t_536: u64 = 0u64;
let mut t_537: Arc<String> = Arc::new(String::new());
let mut t_538: Big = Big::default();
let mut t_539: Big = Big::default();
let mut t_540: Big = Big::default();
let mut t_541: u64 = 0u64;
let mut t_542: Arc<String> = Arc::new(String::new());
let mut t_543: Arc<String> = Arc::new(String::new());
let mut t_544: Big = Big::default();
let mut t_545: Big = Big::default();
let mut t_546: Big = Big::default();
let mut t_547: u64 = 0u64;
let mut t_548: Arc<String> = Arc::new(String::new());
let mut t_549: Big = Big::default();
let mut t_550: Big = Big::default();
let mut t_551: Big = Big::default();
let mut t_552: u64 = 0u64;
let mut t_553: Arc<String> = Arc::new(String::new());
let mut t_554: Arc<String> = Arc::new(String::new());
let mut t_555: Arc<String> = Arc::new(String::new());
let mut t_556: Big = Big::default();
let mut t_557: Big = Big::default();
let mut t_558: Big = Big::default();
let mut t_559: u64 = 0u64;
let mut t_560: Arc<String> = Arc::new(String::new());
let mut t_561: Arc<String> = Arc::new(String::new());
let mut t_562: Arc<String> = Arc::new(String::new());
let mut t_563: Big = Big::default();
let mut t_564: Big = Big::default();
let mut t_565: Big = Big::default();
let mut t_566: u64 = 0u64;
let mut t_567: Arc<String> = Arc::new(String::new());
let mut t_568: Big = Big::default();
let mut t_569: Big = Big::default();
let mut t_570: Big = Big::default();
let mut t_571: u64 = 0u64;
let mut t_572: Arc<String> = Arc::new(String::new());
let mut t_573: Big = Big::default();
let mut t_574: Big = Big::default();
let mut t_575: Big = Big::default();
let mut t_576: u64 = 0u64;
let mut t_577: Arc<String> = Arc::new(String::new());
let mut t_578: Big = Big::default();
let mut t_579: Big = Big::default();
let mut t_580: Big = Big::default();
let mut t_581: u64 = 0u64;
let mut t_582: Arc<String> = Arc::new(String::new());
let mut t_583: Arc<String> = Arc::new(String::new());
let mut t_584: Big = Big::default();
let mut t_585: Big = Big::default();
let mut t_586: Big = Big::default();
let mut t_587: u64 = 0u64;
let mut t_588: Arc<String> = Arc::new(String::new());
let mut t_589: Big = Big::default();
let mut t_590: Big = Big::default();
let mut t_591: Big = Big::default();
let mut t_592: u64 = 0u64;
let mut t_593: Arc<String> = Arc::new(String::new());
let mut t_594: Arc<String> = Arc::new(String::new());
let mut t_595: Big = Big::default();
let mut t_596: Big = Big::default();
let mut t_597: Big = Big::default();
let mut t_598: u64 = 0u64;
let mut t_599: Arc<String> = Arc::new(String::new());
let mut t_600: Big = Big::default();
let mut t_601: Big = Big::default();
let mut t_602: Big = Big::default();
let mut t_603: u64 = 0u64;
let mut t_604: Arc<String> = Arc::new(String::new());
let mut t_605: Arc<String> = Arc::new(String::new());
let mut t_606: Big = Big::default();
let mut t_607: Big = Big::default();
let mut t_608: Big = Big::default();
let mut t_609: u64 = 0u64;
let mut t_610: Arc<String> = Arc::new(String::new());
let mut t_611: Big = Big::default();
let mut t_612: Big = Big::default();
let mut t_613: Big = Big::default();
let mut t_614: u64 = 0u64;
let mut t_615: Arc<String> = Arc::new(String::new());
let mut t_616: Arc<String> = Arc::new(String::new());
let mut t_617: Arc<String> = Arc::new(String::new());
let mut t_618: Big = Big::default();
let mut t_619: Big = Big::default();
let mut t_620: Big = Big::default();
let mut t_621: u64 = 0u64;
let mut t_622: Arc<String> = Arc::new(String::new());
let mut t_623: Arc<String> = Arc::new(String::new());
let mut t_624: Arc<String> = Arc::new(String::new());
let mut t_625: Arc<String> = Arc::new(String::new());
let mut t_626: Big = Big::default();
let mut t_627: Big = Big::default();
let mut t_628: Big = Big::default();
let mut t_629: u64 = 0u64;
let mut t_630: Arc<String> = Arc::new(String::new());
let mut t_631: Big = Big::default();
let mut t_632: Big = Big::default();
let mut t_633: Big = Big::default();
let mut t_634: u64 = 0u64;
let mut t_635: Arc<String> = Arc::new(String::new());
let mut t_636: Big = Big::default();
let mut t_637: Big = Big::default();
let mut t_638: Big = Big::default();
let mut t_639: u64 = 0u64;
let mut t_640: Arc<String> = Arc::new(String::new());
let mut t_641: Big = Big::default();
let mut t_642: Big = Big::default();
let mut t_643: Big = Big::default();
let mut t_644: u64 = 0u64;
let mut t_645: Arc<String> = Arc::new(String::new());
let mut t_646: Arc<String> = Arc::new(String::new());
let mut t_647: Big = Big::default();
let mut t_648: Big = Big::default();
let mut t_649: Big = Big::default();
let mut t_650: u64 = 0u64;
let mut t_651: Arc<String> = Arc::new(String::new());
let mut t_652: Big = Big::default();
let mut t_653: Big = Big::default();
let mut t_654: Big = Big::default();
let mut t_655: u64 = 0u64;
let mut t_656: Arc<String> = Arc::new(String::new());
let mut t_657: Arc<String> = Arc::new(String::new());
let mut t_658: Big = Big::default();
let mut t_659: Big = Big::default();
let mut t_660: Big = Big::default();
let mut t_661: u64 = 0u64;
let mut t_662: Arc<String> = Arc::new(String::new());
let mut t_663: Big = Big::default();
let mut t_664: Big = Big::default();
let mut t_665: Big = Big::default();
let mut t_666: u64 = 0u64;
let mut t_667: Arc<String> = Arc::new(String::new());
let mut t_668: Arc<String> = Arc::new(String::new());
let mut t_669: Big = Big::default();
let mut t_670: Big = Big::default();
let mut t_671: Big = Big::default();
let mut t_672: u64 = 0u64;
let mut t_673: Arc<String> = Arc::new(String::new());
let mut t_674: Big = Big::default();
let mut t_675: Big = Big::default();
let mut t_676: Big = Big::default();
let mut t_677: u64 = 0u64;
let mut t_678: Arc<String> = Arc::new(String::new());
let mut t_679: Arc<String> = Arc::new(String::new());
let mut t_680: Arc<String> = Arc::new(String::new());
let mut t_681: Big = Big::default();
let mut t_682: Big = Big::default();
let mut t_683: Big = Big::default();
let mut t_684: u64 = 0u64;
let mut t_685: Arc<String> = Arc::new(String::new());
let mut t_686: Arc<String> = Arc::new(String::new());
let mut t_687: Arc<String> = Arc::new(String::new());
let mut t_688: Arc<String> = Arc::new(String::new());
let mut t_689: Big = Big::default();
let mut t_690: Big = Big::default();
let mut t_691: Big = Big::default();
let mut t_692: u64 = 0u64;
let mut t_693: Arc<String> = Arc::new(String::new());
let mut t_694: Big = Big::default();
let mut t_695: Big = Big::default();
let mut t_696: Big = Big::default();
let mut t_697: u64 = 0u64;
let mut t_698: Arc<String> = Arc::new(String::new());
let mut t_699: Big = Big::default();
let mut t_700: Big = Big::default();
let mut t_701: Big = Big::default();
let mut t_702: u64 = 0u64;
let mut t_703: Arc<String> = Arc::new(String::new());
let mut t_704: Big = Big::default();
let mut t_705: Big = Big::default();
let mut t_706: Big = Big::default();
let mut t_707: u64 = 0u64;
let mut t_708: Arc<String> = Arc::new(String::new());
let mut t_709: Arc<String> = Arc::new(String::new());
let mut t_710: Big = Big::default();
let mut t_711: Big = Big::default();
let mut t_712: Big = Big::default();
let mut t_713: u64 = 0u64;
let mut t_714: Arc<String> = Arc::new(String::new());
let mut t_715: Big = Big::default();
let mut t_716: Big = Big::default();
let mut t_717: Big = Big::default();
let mut t_718: u64 = 0u64;
let mut t_719: Arc<String> = Arc::new(String::new());
let mut t_720: Arc<String> = Arc::new(String::new());
let mut t_721: Big = Big::default();
let mut t_722: Big = Big::default();
let mut t_723: Big = Big::default();
let mut t_724: u64 = 0u64;
let mut t_725: Arc<String> = Arc::new(String::new());
let mut t_726: Big = Big::default();
let mut t_727: Big = Big::default();
let mut t_728: Big = Big::default();
let mut t_729: u64 = 0u64;
let mut t_730: Arc<String> = Arc::new(String::new());
let mut t_731: Arc<String> = Arc::new(String::new());
let mut t_732: Big = Big::default();
let mut t_733: Big = Big::default();
let mut t_734: Big = Big::default();
let mut t_735: u64 = 0u64;
let mut t_736: Arc<String> = Arc::new(String::new());
let mut t_737: Big = Big::default();
let mut t_738: Big = Big::default();
let mut t_739: Big = Big::default();
let mut t_740: u64 = 0u64;
let mut t_741: Arc<String> = Arc::new(String::new());
let mut t_742: Arc<String> = Arc::new(String::new());
let mut t_743: Arc<String> = Arc::new(String::new());
let mut t_744: Big = Big::default();
let mut t_745: Big = Big::default();
let mut t_746: Big = Big::default();
let mut t_747: u64 = 0u64;
let mut t_748: Arc<String> = Arc::new(String::new());
let mut t_749: Arc<String> = Arc::new(String::new());
let mut t_750: Arc<String> = Arc::new(String::new());
let mut t_751: Arc<String> = Arc::new(String::new());
let mut t_752: Big = Big::default();
let mut t_753: Big = Big::default();
let mut t_754: Big = Big::default();
let mut t_755: u64 = 0u64;
let mut t_756: Arc<String> = Arc::new(String::new());
let mut t_757: Big = Big::default();
let mut t_758: Big = Big::default();
let mut t_759: Big = Big::default();
let mut t_760: u64 = 0u64;
let mut t_761: Arc<String> = Arc::new(String::new());
let mut t_762: Big = Big::default();
let mut t_763: Big = Big::default();
let mut t_764: Big = Big::default();
let mut t_765: u64 = 0u64;
let mut t_766: Arc<String> = Arc::new(String::new());
let mut t_767: Big = Big::default();
let mut t_768: Big = Big::default();
let mut t_769: Big = Big::default();
let mut t_770: u64 = 0u64;
let mut t_771: Arc<String> = Arc::new(String::new());
let mut t_772: Arc<String> = Arc::new(String::new());
let mut t_773: Big = Big::default();
let mut t_774: Big = Big::default();
let mut t_775: Big = Big::default();
let mut t_776: u64 = 0u64;
let mut t_777: Arc<String> = Arc::new(String::new());
let mut t_778: Big = Big::default();
let mut t_779: Big = Big::default();
let mut t_780: Big = Big::default();
let mut t_781: u64 = 0u64;
let mut t_782: Arc<String> = Arc::new(String::new());
let mut t_783: Arc<String> = Arc::new(String::new());
let mut t_784: Big = Big::default();
let mut t_785: Big = Big::default();
let mut t_786: Big = Big::default();
let mut t_787: u64 = 0u64;
let mut t_788: Arc<String> = Arc::new(String::new());
let mut t_789: Big = Big::default();
let mut t_790: Big = Big::default();
let mut t_791: Big = Big::default();
let mut t_792: u64 = 0u64;
let mut t_793: Arc<String> = Arc::new(String::new());
let mut t_794: Arc<String> = Arc::new(String::new());
let mut t_795: Big = Big::default();
let mut t_796: Big = Big::default();
let mut t_797: Big = Big::default();
let mut t_798: u64 = 0u64;
let mut t_799: Arc<String> = Arc::new(String::new());
let mut t_800: Big = Big::default();
let mut t_801: Big = Big::default();
let mut t_802: Big = Big::default();
let mut t_803: u64 = 0u64;
let mut t_804: Arc<String> = Arc::new(String::new());
let mut t_805: Arc<String> = Arc::new(String::new());
let mut t_806: Arc<String> = Arc::new(String::new());
let mut t_807: Big = Big::default();
let mut t_808: Big = Big::default();
let mut t_809: Big = Big::default();
let mut t_810: u64 = 0u64;
let mut t_811: Arc<String> = Arc::new(String::new());
let mut t_812: Arc<String> = Arc::new(String::new());
let mut r_813: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_814: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_815: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_816: Big = Big::default();
let mut t_817: Big = Big::default();
let mut t_818: u8 = 0u8;
let mut t_819: Big = Big::default();
let mut t_820: Big = Big::default();
let mut t_821: Big = Big::default();
let mut t_822: u64 = 0u64;
let mut t_823: Arc<String> = Arc::new(String::new());
let mut t_824: Arc<String> = Arc::new(String::new());
let mut t_825: Arc<String> = Arc::new(String::new());
let mut t_826: u8 = 0u8;
let mut t_827: Big = Big::default();
let mut t_828: Big = Big::default();
let mut t_829: Big = Big::default();
let mut t_830: u64 = 0u64;
let mut t_831: Arc<String> = Arc::new(String::new());
let mut t_832: Big = Big::default();
let mut t_833: Big = Big::default();
let mut t_834: u8 = 0u8;
let mut t_835: Big = Big::default();
let mut t_836: Big = Big::default();
let mut t_837: u8 = 0u8;
let mut t_838: Big = Big::default();
let mut t_839: Big = Big::default();
let mut t_840: Big = Big::default();
let mut t_841: u64 = 0u64;
let mut t_842: Arc<String> = Arc::new(String::new());
let mut t_843: Big = Big::default();
let mut t_844: Big = Big::default();
let mut t_845: u8 = 0u8;
let mut t_846: Big = Big::default();
let mut t_847: Big = Big::default();
let mut t_848: u8 = 0u8;
let mut t_849: u8 = 0u8;
let mut t_850: Big = Big::default();
let mut t_851: Big = Big::default();
let mut t_852: Big = Big::default();
let mut t_853: u64 = 0u64;
let mut t_854: Arc<String> = Arc::new(String::new());
let mut t_855: Big = Big::default();
let mut t_856: Big = Big::default();
let mut t_857: u8 = 0u8;
let mut t_858: Big = Big::default();
let mut t_859: Big = Big::default();
let mut t_860: u8 = 0u8;
let mut t_861: u8 = 0u8;
let mut t_862: Big = Big::default();
let mut t_863: Big = Big::default();
let mut t_864: Big = Big::default();
let mut t_865: u64 = 0u64;
let mut t_866: Arc<String> = Arc::new(String::new());
let mut t_867: Big = Big::default();
let mut t_868: Big = Big::default();
let mut t_869: u8 = 0u8;
let mut t_870: Big = Big::default();
let mut t_871: Big = Big::default();
let mut t_872: u8 = 0u8;
let mut t_873: u8 = 0u8;
let mut t_897: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_898: Big = Big::default();
let mut t_899: Big = Big::default();
let mut t_900: Big = Big::default();
let mut t_901: u64 = 0u64;
let mut t_902: Arc<String> = Arc::new(String::new());
let mut t_903: Big = Big::default();
let mut t_904: Big = Big::default();
let mut t_905: Big = Big::default();
let mut t_906: u64 = 0u64;
let mut t_907: Arc<String> = Arc::new(String::new());
let mut t_908: Big = Big::default();
let mut t_909: Big = Big::default();
let mut t_910: Big = Big::default();
let mut t_911: u64 = 0u64;
let mut t_912: Arc<String> = Arc::new(String::new());
let mut t_913: Big = Big::default();
let mut t_914: Big = Big::default();
let mut t_915: Big = Big::default();
let mut t_916: u64 = 0u64;
let mut t_917: Arc<String> = Arc::new(String::new());
let mut t_918: Arc<String> = Arc::new(String::new());
let mut t_919: Big = Big::default();
let mut t_920: Big = Big::default();
let mut t_921: Big = Big::default();
let mut t_922: u64 = 0u64;
let mut t_923: Arc<String> = Arc::new(String::new());
let mut t_924: Big = Big::default();
let mut t_925: Big = Big::default();
let mut t_926: Big = Big::default();
let mut t_927: u64 = 0u64;
let mut t_928: Arc<String> = Arc::new(String::new());
let mut t_929: Arc<String> = Arc::new(String::new());
let mut t_930: Big = Big::default();
let mut t_931: Big = Big::default();
let mut t_932: Big = Big::default();
let mut t_933: u64 = 0u64;
let mut t_934: Arc<String> = Arc::new(String::new());
let mut t_935: Big = Big::default();
let mut t_936: Big = Big::default();
let mut t_937: Big = Big::default();
let mut t_938: u64 = 0u64;
let mut t_939: Arc<String> = Arc::new(String::new());
let mut t_940: Arc<String> = Arc::new(String::new());
let mut t_941: Big = Big::default();
let mut t_942: Big = Big::default();
let mut t_943: Big = Big::default();
let mut t_944: u64 = 0u64;
let mut t_945: Arc<String> = Arc::new(String::new());
let mut t_946: Big = Big::default();
let mut t_947: Big = Big::default();
let mut t_948: Big = Big::default();
let mut t_949: u64 = 0u64;
let mut t_950: Arc<String> = Arc::new(String::new());
let mut t_951: Arc<String> = Arc::new(String::new());
let mut t_952: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_953: u8 = 0u8;
let mut t_954: Big = Big::default();
let mut t_955: Big = Big::default();
let mut t_956: Big = Big::default();
let mut t_957: u64 = 0u64;
let mut t_958: Arc<String> = Arc::new(String::new());
let mut t_959: Big = Big::default();
let mut t_960: Big = Big::default();
let mut t_961: Big = Big::default();
let mut t_962: u64 = 0u64;
let mut t_963: Arc<String> = Arc::new(String::new());
let mut t_964: Big = Big::default();
let mut t_965: Big = Big::default();
let mut t_966: Big = Big::default();
let mut t_967: u64 = 0u64;
let mut t_968: Arc<String> = Arc::new(String::new());
let mut t_969: Big = Big::default();
let mut t_970: Big = Big::default();
let mut t_971: Big = Big::default();
let mut t_972: u64 = 0u64;
let mut t_973: Arc<String> = Arc::new(String::new());
let mut t_974: Arc<String> = Arc::new(String::new());
let mut t_975: Big = Big::default();
let mut t_976: Big = Big::default();
let mut t_977: Big = Big::default();
let mut t_978: u64 = 0u64;
let mut t_979: Arc<String> = Arc::new(String::new());
let mut t_980: Big = Big::default();
let mut t_981: Big = Big::default();
let mut t_982: Big = Big::default();
let mut t_983: u64 = 0u64;
let mut t_984: Arc<String> = Arc::new(String::new());
let mut t_985: Arc<String> = Arc::new(String::new());
let mut t_986: Big = Big::default();
let mut t_987: Big = Big::default();
let mut t_988: Big = Big::default();
let mut t_989: u64 = 0u64;
let mut t_990: Arc<String> = Arc::new(String::new());
let mut t_991: Big = Big::default();
let mut t_992: Big = Big::default();
let mut t_993: Big = Big::default();
let mut t_994: u64 = 0u64;
let mut t_995: Arc<String> = Arc::new(String::new());
let mut t_996: Arc<String> = Arc::new(String::new());
let mut t_997: Big = Big::default();
let mut t_998: Big = Big::default();
let mut t_999: Big = Big::default();
let mut t_1000: u64 = 0u64;
let mut t_1001: Arc<String> = Arc::new(String::new());
let mut t_1002: Big = Big::default();
let mut t_1003: Big = Big::default();
let mut t_1004: Big = Big::default();
let mut t_1005: u64 = 0u64;
let mut t_1006: Arc<String> = Arc::new(String::new());
let mut t_1007: Arc<String> = Arc::new(String::new());
let mut t_1008: Arc<String> = Arc::new(String::new());
let mut t_1009: Big = Big::default();
let mut t_1010: Big = Big::default();
let mut t_1011: Big = Big::default();
let mut t_1012: u64 = 0u64;
let mut t_1013: Arc<String> = Arc::new(String::new());
let mut t_1014: Arc<String> = Arc::new(String::new());
let mut t_1015: Arc<String> = Arc::new(String::new());
let mut t_1016: Big = Big::default();
let mut t_1017: Big = Big::default();
let mut t_1018: Big = Big::default();
let mut t_1019: u64 = 0u64;
let mut t_1020: Arc<String> = Arc::new(String::new());
let mut t_1021: Big = Big::default();
let mut t_1022: Big = Big::default();
let mut t_1023: Big = Big::default();
let mut t_1024: u64 = 0u64;
let mut t_1025: Arc<String> = Arc::new(String::new());
let mut t_1026: Big = Big::default();
let mut t_1027: Big = Big::default();
let mut t_1028: Big = Big::default();
let mut t_1029: u64 = 0u64;
let mut t_1030: Arc<String> = Arc::new(String::new());
let mut t_1031: Big = Big::default();
let mut t_1032: Big = Big::default();
let mut t_1033: Big = Big::default();
let mut t_1034: u64 = 0u64;
let mut t_1035: Arc<String> = Arc::new(String::new());
let mut t_1036: Arc<String> = Arc::new(String::new());
let mut t_1037: Big = Big::default();
let mut t_1038: Big = Big::default();
let mut t_1039: Big = Big::default();
let mut t_1040: u64 = 0u64;
let mut t_1041: Arc<String> = Arc::new(String::new());
let mut t_1042: Big = Big::default();
let mut t_1043: Big = Big::default();
let mut t_1044: Big = Big::default();
let mut t_1045: u64 = 0u64;
let mut t_1046: Arc<String> = Arc::new(String::new());
let mut t_1047: Arc<String> = Arc::new(String::new());
let mut t_1048: Big = Big::default();
let mut t_1049: Big = Big::default();
let mut t_1050: Big = Big::default();
let mut t_1051: u64 = 0u64;
let mut t_1052: Arc<String> = Arc::new(String::new());
let mut t_1053: Big = Big::default();
let mut t_1054: Big = Big::default();
let mut t_1055: Big = Big::default();
let mut t_1056: u64 = 0u64;
let mut t_1057: Arc<String> = Arc::new(String::new());
let mut t_1058: Arc<String> = Arc::new(String::new());
let mut t_1059: Big = Big::default();
let mut t_1060: Big = Big::default();
let mut t_1061: Big = Big::default();
let mut t_1062: u64 = 0u64;
let mut t_1063: Arc<String> = Arc::new(String::new());
let mut t_1064: Big = Big::default();
let mut t_1065: Big = Big::default();
let mut t_1066: Big = Big::default();
let mut t_1067: u64 = 0u64;
let mut t_1068: Arc<String> = Arc::new(String::new());
let mut t_1069: Arc<String> = Arc::new(String::new());
let mut t_1070: Arc<String> = Arc::new(String::new());
let mut t_1071: Big = Big::default();
let mut t_1072: Big = Big::default();
let mut t_1073: Big = Big::default();
let mut t_1074: u64 = 0u64;
let mut t_1075: Arc<String> = Arc::new(String::new());
let mut t_1076: Arc<String> = Arc::new(String::new());
let mut t_1077: Arc<String> = Arc::new(String::new());
let mut t_1078: Arc<String> = Arc::new(String::new());
let mut t_1079: Big = Big::default();
let mut t_1080: Big = Big::default();
let mut t_1081: Big = Big::default();
let mut t_1082: u64 = 0u64;
let mut t_1083: Arc<String> = Arc::new(String::new());
let mut t_1084: Big = Big::default();
let mut t_1085: Big = Big::default();
let mut t_1086: Big = Big::default();
let mut t_1087: u64 = 0u64;
let mut t_1088: Arc<String> = Arc::new(String::new());
let mut t_1089: Big = Big::default();
let mut t_1090: Big = Big::default();
let mut t_1091: Big = Big::default();
let mut t_1092: u64 = 0u64;
let mut t_1093: Arc<String> = Arc::new(String::new());
let mut t_1094: Big = Big::default();
let mut t_1095: Big = Big::default();
let mut t_1096: Big = Big::default();
let mut t_1097: u64 = 0u64;
let mut t_1098: Arc<String> = Arc::new(String::new());
let mut t_1099: Arc<String> = Arc::new(String::new());
let mut t_1100: Big = Big::default();
let mut t_1101: Big = Big::default();
let mut t_1102: Big = Big::default();
let mut t_1103: u64 = 0u64;
let mut t_1104: Arc<String> = Arc::new(String::new());
let mut t_1105: Big = Big::default();
let mut t_1106: Big = Big::default();
let mut t_1107: Big = Big::default();
let mut t_1108: u64 = 0u64;
let mut t_1109: Arc<String> = Arc::new(String::new());
let mut t_1110: Arc<String> = Arc::new(String::new());
let mut t_1111: Big = Big::default();
let mut t_1112: Big = Big::default();
let mut t_1113: Big = Big::default();
let mut t_1114: u64 = 0u64;
let mut t_1115: Arc<String> = Arc::new(String::new());
let mut t_1116: Big = Big::default();
let mut t_1117: Big = Big::default();
let mut t_1118: Big = Big::default();
let mut t_1119: u64 = 0u64;
let mut t_1120: Arc<String> = Arc::new(String::new());
let mut t_1121: Arc<String> = Arc::new(String::new());
let mut t_1122: Big = Big::default();
let mut t_1123: Big = Big::default();
let mut t_1124: Big = Big::default();
let mut t_1125: u64 = 0u64;
let mut t_1126: Arc<String> = Arc::new(String::new());
let mut t_1127: Big = Big::default();
let mut t_1128: Big = Big::default();
let mut t_1129: Big = Big::default();
let mut t_1130: u64 = 0u64;
let mut t_1131: Arc<String> = Arc::new(String::new());
let mut t_1132: Arc<String> = Arc::new(String::new());
let mut t_1133: Arc<String> = Arc::new(String::new());
let mut t_1134: Big = Big::default();
let mut t_1135: Big = Big::default();
let mut t_1136: Big = Big::default();
let mut t_1137: u64 = 0u64;
let mut t_1138: Arc<String> = Arc::new(String::new());
let mut t_1139: Arc<String> = Arc::new(String::new());
let mut t_1140: Arc<String> = Arc::new(String::new());
let mut t_1141: Arc<String> = Arc::new(String::new());
let mut t_1142: Big = Big::default();
let mut t_1143: Big = Big::default();
let mut t_1144: Big = Big::default();
let mut t_1145: u64 = 0u64;
let mut t_1146: Arc<String> = Arc::new(String::new());
let mut t_1147: Big = Big::default();
let mut t_1148: Big = Big::default();
let mut t_1149: Big = Big::default();
let mut t_1150: u64 = 0u64;
let mut t_1151: Arc<String> = Arc::new(String::new());
let mut t_1152: Big = Big::default();
let mut t_1153: Big = Big::default();
let mut t_1154: Big = Big::default();
let mut t_1155: u64 = 0u64;
let mut t_1156: Arc<String> = Arc::new(String::new());
let mut t_1157: Big = Big::default();
let mut t_1158: Big = Big::default();
let mut t_1159: Big = Big::default();
let mut t_1160: u64 = 0u64;
let mut t_1161: Arc<String> = Arc::new(String::new());
let mut t_1162: Arc<String> = Arc::new(String::new());
let mut t_1163: Big = Big::default();
let mut t_1164: Big = Big::default();
let mut t_1165: Big = Big::default();
let mut t_1166: u64 = 0u64;
let mut t_1167: Arc<String> = Arc::new(String::new());
let mut t_1168: Big = Big::default();
let mut t_1169: Big = Big::default();
let mut t_1170: Big = Big::default();
let mut t_1171: u64 = 0u64;
let mut t_1172: Arc<String> = Arc::new(String::new());
let mut t_1173: Arc<String> = Arc::new(String::new());
let mut t_1174: Big = Big::default();
let mut t_1175: Big = Big::default();
let mut t_1176: Big = Big::default();
let mut t_1177: u64 = 0u64;
let mut t_1178: Arc<String> = Arc::new(String::new());
let mut t_1179: Big = Big::default();
let mut t_1180: Big = Big::default();
let mut t_1181: Big = Big::default();
let mut t_1182: u64 = 0u64;
let mut t_1183: Arc<String> = Arc::new(String::new());
let mut t_1184: Arc<String> = Arc::new(String::new());
let mut t_1185: Big = Big::default();
let mut t_1186: Big = Big::default();
let mut t_1187: Big = Big::default();
let mut t_1188: u64 = 0u64;
let mut t_1189: Arc<String> = Arc::new(String::new());
let mut t_1190: Big = Big::default();
let mut t_1191: Big = Big::default();
let mut t_1192: Big = Big::default();
let mut t_1193: u64 = 0u64;
let mut t_1194: Arc<String> = Arc::new(String::new());
let mut t_1195: Arc<String> = Arc::new(String::new());
let mut t_1196: Arc<String> = Arc::new(String::new());
let mut t_1197: Big = Big::default();
let mut t_1198: Big = Big::default();
let mut t_1199: Big = Big::default();
let mut t_1200: u64 = 0u64;
let mut t_1201: Arc<String> = Arc::new(String::new());
let mut t_1202: Arc<String> = Arc::new(String::new());
let mut t_1203: Arc<String> = Arc::new(String::new());
let mut t_1204: Arc<String> = Arc::new(String::new());
let mut t_1205: Big = Big::default();
let mut t_1206: Big = Big::default();
let mut t_1207: Big = Big::default();
let mut t_1208: u64 = 0u64;
let mut t_1209: Arc<String> = Arc::new(String::new());
let mut t_1210: Big = Big::default();
let mut t_1211: Big = Big::default();
let mut t_1212: Big = Big::default();
let mut t_1213: u64 = 0u64;
let mut t_1214: Arc<String> = Arc::new(String::new());
let mut t_1215: Big = Big::default();
let mut t_1216: Big = Big::default();
let mut t_1217: Big = Big::default();
let mut t_1218: u64 = 0u64;
let mut t_1219: Arc<String> = Arc::new(String::new());
let mut t_1220: Big = Big::default();
let mut t_1221: Big = Big::default();
let mut t_1222: Big = Big::default();
let mut t_1223: u64 = 0u64;
let mut t_1224: Arc<String> = Arc::new(String::new());
let mut t_1225: Arc<String> = Arc::new(String::new());
let mut t_1226: Big = Big::default();
let mut t_1227: Big = Big::default();
let mut t_1228: Big = Big::default();
let mut t_1229: u64 = 0u64;
let mut t_1230: Arc<String> = Arc::new(String::new());
let mut t_1231: Big = Big::default();
let mut t_1232: Big = Big::default();
let mut t_1233: Big = Big::default();
let mut t_1234: u64 = 0u64;
let mut t_1235: Arc<String> = Arc::new(String::new());
let mut t_1236: Arc<String> = Arc::new(String::new());
let mut t_1237: Big = Big::default();
let mut t_1238: Big = Big::default();
let mut t_1239: Big = Big::default();
let mut t_1240: u64 = 0u64;
let mut t_1241: Arc<String> = Arc::new(String::new());
let mut t_1242: Big = Big::default();
let mut t_1243: Big = Big::default();
let mut t_1244: Big = Big::default();
let mut t_1245: u64 = 0u64;
let mut t_1246: Arc<String> = Arc::new(String::new());
let mut t_1247: Arc<String> = Arc::new(String::new());
let mut t_1248: Big = Big::default();
let mut t_1249: Big = Big::default();
let mut t_1250: Big = Big::default();
let mut t_1251: u64 = 0u64;
let mut t_1252: Arc<String> = Arc::new(String::new());
let mut t_1253: Big = Big::default();
let mut t_1254: Big = Big::default();
let mut t_1255: Big = Big::default();
let mut t_1256: u64 = 0u64;
let mut t_1257: Arc<String> = Arc::new(String::new());
let mut t_1258: Arc<String> = Arc::new(String::new());
let mut t_1259: Arc<String> = Arc::new(String::new());
let mut t_1260: Big = Big::default();
let mut t_1261: Big = Big::default();
let mut t_1262: Big = Big::default();
let mut t_1263: u64 = 0u64;
let mut t_1264: Arc<String> = Arc::new(String::new());
let mut t_1265: Arc<String> = Arc::new(String::new());
let mut r_1266: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1267: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1268: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1269: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1270: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1271: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1272: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1273: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1274: Arc<String> = Arc::new(String::new());
let mut t_1275: Arc<String> = Arc::new(String::new());
let mut t_1276: Arc<String> = Arc::new(String::new());
let mut v_1277: Arc<String> = Arc::new(String::new());
let mut t_1278: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1279: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_1280: Tstrata_types_Result_d3421c51 = Tstrata_types_Result_d3421c51::__nm_zero();
let mut v_1281: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_1282: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut v_1283: Arc<String> = Arc::new(String::new());
let mut r_1284: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut v_1285: Arc<String> = Arc::new(String::new());
let mut r_1286: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut v_1287: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_1288: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_1289: Tstd_Set_0b61d4a8 = Tstd_Set_0b61d4a8::__nm_zero();
let mut t_1290: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_1291: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut v_1292: Arc<String> = Arc::new(String::new());
let mut r_1293: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut r_1294: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut r_1295: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut v_1296: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut v_1297: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1298: Big = Big::default();
let mut t_1299: Big = Big::default();
let mut t_1300: u8 = 0u8;
let mut t_1301: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut t_1302: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut t_1303: Arc<String> = Arc::new(String::new());
let mut t_1304: u64 = 0u64;
let mut t_1305: u64 = 0u64;
let mut v_1307: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1308: Tstrata_types_Result_46ef12a2 = Tstrata_types_Result_46ef12a2::__nm_zero();
let mut v_1309: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_1310: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1311: Arc<String> = Arc::new(String::new());
let mut r_1312: Tstrata_types_Result_142d2a70 = Tstrata_types_Result_142d2a70::__nm_zero();
let mut v_1313: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1314: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut v_1315: Arc<String> = Arc::new(String::new());
let mut r_1316: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut v_1317: Arc<String> = Arc::new(String::new());
let mut r_1318: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut v_1319: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1320: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_1321: Tstd_Set_518d1d98 = Tstd_Set_518d1d98::__nm_zero();
let mut t_1322: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1323: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut v_1324: Arc<String> = Arc::new(String::new());
let mut r_1325: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut r_1326: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut r_1327: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut v_1328: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut v_1329: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1330: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut t_1331: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut t_1332: Arc<String> = Arc::new(String::new());
let mut t_1333: u64 = 0u64;
let mut t_1334: u64 = 0u64;
let mut v_1336: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1337: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_1338: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1339: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1340: Arc<String> = Arc::new(String::new());
let mut r_1341: Tstrata_types_Result_b458f903 = Tstrata_types_Result_b458f903::__nm_zero();
let mut v_1342: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1343: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_1344: Arc<String> = Arc::new(String::new());
let mut r_1345: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut v_1346: Arc<String> = Arc::new(String::new());
let mut r_1347: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut v_1348: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1349: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1350: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_1351: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1352: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_1353: Arc<String> = Arc::new(String::new());
let mut r_1354: Tstrata_types_Result_b7cb754b = Tstrata_types_Result_b7cb754b::__nm_zero();
let mut r_1355: Tstrata_types_Result_b7cb754b = Tstrata_types_Result_b7cb754b::__nm_zero();
let mut v_1356: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_1357: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1358: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut t_1359: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut t_1360: Arc<String> = Arc::new(String::new());
let mut t_1361: u64 = 0u64;
let mut t_1362: u64 = 0u64;
let mut v_1364: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1365: Tstrata_types_Result_e73f096c = Tstrata_types_Result_e73f096c::__nm_zero();
let mut v_1366: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_1367: Arc<String> = Arc::new(String::new());
let mut t_1368: u8 = 0u8;
let mut t_1369: Arc<String> = Arc::new(String::new());
let mut t_1370: Arc<String> = Arc::new(String::new());
let mut t_1371: Arc<String> = Arc::new(String::new());
let mut t_1372: Arc<String> = Arc::new(String::new());
let mut t_1373: Arc<String> = Arc::new(String::new());
let mut t_1376: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_1377: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1378: u8 = 0u8;
let mut t_1379: Arc<String> = Arc::new(String::new());
let mut t_1380: Arc<String> = Arc::new(String::new());
let mut t_1381: Arc<String> = Arc::new(String::new());
let mut t_1382: Arc<String> = Arc::new(String::new());
let mut t_1383: Arc<String> = Arc::new(String::new());
let mut t_1384: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1385: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1386: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1387: Arc<String> = Arc::new(String::new());
let mut t_1388: u64 = 0u64;
let mut t_1389: u64 = 0u64;
let mut v_1391: Arc<String> = Arc::new(String::new());
let mut t_1392: Arc<String> = Arc::new(String::new());
let mut t_1393: Arc<String> = Arc::new(String::new());
let mut t_1394: Arc<String> = Arc::new(String::new());
let mut r_1395: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1396: Arc<String> = Arc::new(String::new());
let mut r_1397: Arc<String> = Arc::new(String::new());
let mut t_1398: Arc<String> = Arc::new(String::new());
let mut r_1399: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut r_1400: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut v_1401: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1402: Arc<String> = Arc::new(String::new());
let mut t_1403: Arc<String> = Arc::new(String::new());
let mut t_1404: Arc<String> = Arc::new(String::new());
let mut t_1405: Arc<String> = Arc::new(String::new());
let mut t_1406: Arc<String> = Arc::new(String::new());
let mut r_1407: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut v_1408: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_1409: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut v_1410: Arc<String> = Arc::new(String::new());
let mut r_1411: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut v_1412: Arc<String> = Arc::new(String::new());
let mut r_1413: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut v_1414: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1415: Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_EventKind| -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>);
let mut t_1416: Tstd_Set_e3297a79 = Tstd_Set_e3297a79::__nm_zero();
let mut t_1417: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1418: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut v_1419: Arc<String> = Arc::new(String::new());
let mut r_1420: Tstrata_types_Result_c0ed982e = Tstrata_types_Result_c0ed982e::__nm_zero();
let mut r_1421: Tstrata_types_Result_c0ed982e = Tstrata_types_Result_c0ed982e::__nm_zero();
let mut v_1422: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut v_1423: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1424: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_1425: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_1426: Arc<String> = Arc::new(String::new());
let mut t_1427: u64 = 0u64;
let mut t_1428: u64 = 0u64;
let mut v_1430: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1431: Big = Big::default();
let mut t_1432: Big = Big::default();
let mut t_1433: u8 = 0u8;
let mut t_1434: Big = Big::default();
let mut t_1435: Big = Big::default();
let mut t_1436: u8 = 0u8;
let mut t_1437: u8 = 0u8;
let mut r_1438: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1439: Arc<String> = Arc::new(String::new());
let mut t_1440: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_1441: Arc<String> = Arc::new(String::new());
let mut r_1442: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_1443: Arc<String> = Arc::new(String::new());
let mut r_1444: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_1445: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1446: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1447: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1448: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1449: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut v_1450: Arc<String> = Arc::new(String::new());
let mut r_1451: Tstrata_types_Result_ec18d034 = Tstrata_types_Result_ec18d034::__nm_zero();
let mut r_1452: Tstrata_types_Result_ec18d034 = Tstrata_types_Result_ec18d034::__nm_zero();
let mut v_1453: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_1454: Tstrata_types_Selector = Tstrata_types_Selector::__nm_zero();
let mut v_1455: Arc<String> = Arc::new(String::new());
let mut r_1456: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1457: Arc<String> = Arc::new(String::new());
let mut r_1458: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1459: Arc<String> = Arc::new(String::new());
let mut r_1460: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1461: Arc<String> = Arc::new(String::new());
let mut r_1462: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1463: Arc<String> = Arc::new(String::new());
let mut r_1464: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1295 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_0 = __f0;
t_1 = __nm_bofu((((v_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_1294 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e();
} else {
t_4 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_0.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_0[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
v_10 = __f0;
t_11 = k_std_str_is_ascii_64b7761e(t_6.clone());
if (t_11) != 0 {
t_12 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
t_13 = Big::S(32i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
t_38 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_15(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_39 = k_std_str_bytes_33c0a508(t_6.clone());
t_40 = k_std_array_all_2c953a97_u(t_38, t_39);
if (t_40) != 0 {
t_41 = k_std_str_lower_ascii_e68674d5(t_6.clone());
t_42 = Big::S(0i64);
t_43 = Big::S(8i64);
t_44 = __nm_bofu(((__nm_sblen(&*{t_41.clone()})) as u128));
if (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), t_42.clone())) | (__nm_blt(__nm_bsub(t_44.clone(), t_42.clone()), t_43.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_45 = (((__nm_btos(t_42.clone())) as u64)).wrapping_add(((__nm_btos(t_43.clone())) as u64));
if ((((((__nm_sbound(&*{t_41.clone()}, ((__nm_btos(t_42.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_41.clone()}, t_45)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_46 = __nm_sslice(&*{t_41}, ((__nm_btos(t_42)) as u64), ((__nm_btos(t_43)) as u64));
t_47 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_std_str_lower_ascii_e68674d5(t_6.clone());
t_50 = Big::S(8i64);
t_51 = Big::S(4i64);
t_52 = __nm_bofu(((__nm_sblen(&*{t_49.clone()})) as u128));
if (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), t_50.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), t_50.clone()), t_51.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_53 = (((__nm_btos(t_50.clone())) as u64)).wrapping_add(((__nm_btos(t_51.clone())) as u64));
if ((((((__nm_sbound(&*{t_49.clone()}, ((__nm_btos(t_50.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_49.clone()}, t_53)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_54 = __nm_sslice(&*{t_49}, ((__nm_btos(t_50)) as u64), ((__nm_btos(t_51)) as u64));
t_55 = __nm_cat(t_48, &*{t_54});
t_56 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = k_std_str_lower_ascii_e68674d5(t_6.clone());
t_59 = Big::S(12i64);
t_60 = Big::S(4i64);
t_61 = __nm_bofu(((__nm_sblen(&*{t_58.clone()})) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_61.clone(), t_59.clone())) | (__nm_blt(__nm_bsub(t_61.clone(), t_59.clone()), t_60.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_62 = (((__nm_btos(t_59.clone())) as u64)).wrapping_add(((__nm_btos(t_60.clone())) as u64));
if ((((((__nm_sbound(&*{t_58.clone()}, ((__nm_btos(t_59.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_58.clone()}, t_62)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_63 = __nm_sslice(&*{t_58}, ((__nm_btos(t_59)) as u64), ((__nm_btos(t_60)) as u64));
t_64 = __nm_cat(t_57, &*{t_63});
t_65 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_std_str_lower_ascii_e68674d5(t_6.clone());
t_68 = Big::S(16i64);
t_69 = Big::S(4i64);
t_70 = __nm_bofu(((__nm_sblen(&*{t_67.clone()})) as u128));
if (((__nm_blt(t_68.clone(), Big::S(0i64))) | (((__nm_blt(t_69.clone(), Big::S(0i64))) | (((__nm_blt(t_70.clone(), t_68.clone())) | (__nm_blt(__nm_bsub(t_70.clone(), t_68.clone()), t_69.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_71 = (((__nm_btos(t_68.clone())) as u64)).wrapping_add(((__nm_btos(t_69.clone())) as u64));
if ((((((__nm_sbound(&*{t_67.clone()}, ((__nm_btos(t_68.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_67.clone()}, t_71)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_72 = __nm_sslice(&*{t_67}, ((__nm_btos(t_68)) as u64), ((__nm_btos(t_69)) as u64));
t_73 = __nm_cat(t_66, &*{t_72});
t_74 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_75 = __nm_cat(t_73, &*{t_74});
t_76 = k_std_str_lower_ascii_e68674d5(t_6.clone());
t_77 = Big::S(20i64);
t_78 = Big::S(12i64);
t_79 = __nm_bofu(((__nm_sblen(&*{t_76.clone()})) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (((__nm_blt(t_78.clone(), Big::S(0i64))) | (((__nm_blt(t_79.clone(), t_77.clone())) | (__nm_blt(__nm_bsub(t_79.clone(), t_77.clone()), t_78.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_80 = (((__nm_btos(t_77.clone())) as u64)).wrapping_add(((__nm_btos(t_78.clone())) as u64));
if ((((((__nm_sbound(&*{t_76.clone()}, ((__nm_btos(t_77.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_76.clone()}, t_80)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_81 = __nm_sslice(&*{t_76}, ((__nm_btos(t_77)) as u64), ((__nm_btos(t_78)) as u64));
t_82 = __nm_cat(t_75, &*{t_81});
r_83 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_82)) };
} else {
r_83 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
r_1272 = r_83;
} else {
t_84 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
t_85 = Big::S(36i64);
t_86 = __nm_beq(t_84, t_85);
if (t_86) != 0 {
t_87 = Big::S(8i64);
t_88 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_87.clone(), Big::S(0i64))) | (__nm_ble(t_88, t_87.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_89 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_87)) as u64));
t_90 = __nm_bofu(((t_89) as u128));
t_91 = Big::S(45i64);
t_92 = __nm_beq(t_90, t_91);
t_93 = Big::S(13i64);
t_94 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_ble(t_94, t_93.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_95 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_93)) as u64));
t_96 = __nm_bofu(((t_95) as u128));
t_97 = Big::S(45i64);
t_98 = __nm_beq(t_96, t_97);
t_99 = ((t_92) & (t_98));
t_100 = Big::S(18i64);
t_101 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_100.clone(), Big::S(0i64))) | (__nm_ble(t_101, t_100.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_102 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_100)) as u64));
t_103 = __nm_bofu(((t_102) as u128));
t_104 = Big::S(45i64);
t_105 = __nm_beq(t_103, t_104);
t_106 = ((t_99) & (t_105));
t_107 = Big::S(23i64);
t_108 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_107.clone(), Big::S(0i64))) | (__nm_ble(t_108, t_107.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_109 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_107)) as u64));
t_110 = __nm_bofu(((t_109) as u128));
t_111 = Big::S(45i64);
t_112 = __nm_beq(t_110, t_111);
t_113 = ((t_106) & (t_112));
if (t_113) != 0 {
t_137 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_114(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_138 = Big::S(0i64);
t_139 = Big::S(8i64);
t_140 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_138.clone(), Big::S(0i64))) | (((__nm_blt(t_139.clone(), Big::S(0i64))) | (((__nm_blt(t_140.clone(), t_138.clone())) | (__nm_blt(__nm_bsub(t_140.clone(), t_138.clone()), t_139.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_141 = (((__nm_btos(t_138.clone())) as u64)).wrapping_add(((__nm_btos(t_139.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_138.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_141)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_142 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_138)) as u64), ((__nm_btos(t_139)) as u64));
t_143 = Big::S(9i64);
t_144 = Big::S(4i64);
t_145 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_143.clone(), Big::S(0i64))) | (((__nm_blt(t_144.clone(), Big::S(0i64))) | (((__nm_blt(t_145.clone(), t_143.clone())) | (__nm_blt(__nm_bsub(t_145.clone(), t_143.clone()), t_144.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_146 = (((__nm_btos(t_143.clone())) as u64)).wrapping_add(((__nm_btos(t_144.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_143.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_146)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_147 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_143)) as u64), ((__nm_btos(t_144)) as u64));
t_148 = __nm_cat(t_142, &*{t_147});
t_149 = Big::S(14i64);
t_150 = Big::S(4i64);
t_151 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_149.clone(), Big::S(0i64))) | (((__nm_blt(t_150.clone(), Big::S(0i64))) | (((__nm_blt(t_151.clone(), t_149.clone())) | (__nm_blt(__nm_bsub(t_151.clone(), t_149.clone()), t_150.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_152 = (((__nm_btos(t_149.clone())) as u64)).wrapping_add(((__nm_btos(t_150.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_149.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_152)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_153 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_149)) as u64), ((__nm_btos(t_150)) as u64));
t_154 = __nm_cat(t_148, &*{t_153});
t_155 = Big::S(19i64);
t_156 = Big::S(4i64);
t_157 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_155.clone(), Big::S(0i64))) | (((__nm_blt(t_156.clone(), Big::S(0i64))) | (((__nm_blt(t_157.clone(), t_155.clone())) | (__nm_blt(__nm_bsub(t_157.clone(), t_155.clone()), t_156.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_158 = (((__nm_btos(t_155.clone())) as u64)).wrapping_add(((__nm_btos(t_156.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_155.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_158)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_159 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_155)) as u64), ((__nm_btos(t_156)) as u64));
t_160 = __nm_cat(t_154, &*{t_159});
t_161 = Big::S(24i64);
t_162 = Big::S(12i64);
t_163 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_161.clone(), Big::S(0i64))) | (((__nm_blt(t_162.clone(), Big::S(0i64))) | (((__nm_blt(t_163.clone(), t_161.clone())) | (__nm_blt(__nm_bsub(t_163.clone(), t_161.clone()), t_162.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_164 = (((__nm_btos(t_161.clone())) as u64)).wrapping_add(((__nm_btos(t_162.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_161.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_164)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_165 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_161)) as u64), ((__nm_btos(t_162)) as u64));
t_166 = __nm_cat(t_160, &*{t_165});
t_167 = k_std_str_bytes_33c0a508(t_166);
t_168 = k_std_array_all_2c953a97_u(t_137, t_167);
if (t_168) != 0 {
t_169 = Big::S(0i64);
t_170 = Big::S(8i64);
t_171 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_169.clone(), Big::S(0i64))) | (((__nm_blt(t_170.clone(), Big::S(0i64))) | (((__nm_blt(t_171.clone(), t_169.clone())) | (__nm_blt(__nm_bsub(t_171.clone(), t_169.clone()), t_170.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_172 = (((__nm_btos(t_169.clone())) as u64)).wrapping_add(((__nm_btos(t_170.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_169.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_172)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_173 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_169)) as u64), ((__nm_btos(t_170)) as u64));
t_174 = Big::S(9i64);
t_175 = Big::S(4i64);
t_176 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_174.clone(), Big::S(0i64))) | (((__nm_blt(t_175.clone(), Big::S(0i64))) | (((__nm_blt(t_176.clone(), t_174.clone())) | (__nm_blt(__nm_bsub(t_176.clone(), t_174.clone()), t_175.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_177 = (((__nm_btos(t_174.clone())) as u64)).wrapping_add(((__nm_btos(t_175.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_174.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_177)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_178 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_174)) as u64), ((__nm_btos(t_175)) as u64));
t_179 = __nm_cat(t_173, &*{t_178});
t_180 = Big::S(14i64);
t_181 = Big::S(4i64);
t_182 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_180.clone(), Big::S(0i64))) | (((__nm_blt(t_181.clone(), Big::S(0i64))) | (((__nm_blt(t_182.clone(), t_180.clone())) | (__nm_blt(__nm_bsub(t_182.clone(), t_180.clone()), t_181.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_183 = (((__nm_btos(t_180.clone())) as u64)).wrapping_add(((__nm_btos(t_181.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_180.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_183)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_184 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_180)) as u64), ((__nm_btos(t_181)) as u64));
t_185 = __nm_cat(t_179, &*{t_184});
t_186 = Big::S(19i64);
t_187 = Big::S(4i64);
t_188 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_186.clone(), Big::S(0i64))) | (((__nm_blt(t_187.clone(), Big::S(0i64))) | (((__nm_blt(t_188.clone(), t_186.clone())) | (__nm_blt(__nm_bsub(t_188.clone(), t_186.clone()), t_187.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_189 = (((__nm_btos(t_186.clone())) as u64)).wrapping_add(((__nm_btos(t_187.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_186.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_189)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_190 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_186)) as u64), ((__nm_btos(t_187)) as u64));
t_191 = __nm_cat(t_185, &*{t_190});
t_192 = Big::S(24i64);
t_193 = Big::S(12i64);
t_194 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_192.clone(), Big::S(0i64))) | (((__nm_blt(t_193.clone(), Big::S(0i64))) | (((__nm_blt(t_194.clone(), t_192.clone())) | (__nm_blt(__nm_bsub(t_194.clone(), t_192.clone()), t_193.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_195 = (((__nm_btos(t_192.clone())) as u64)).wrapping_add(((__nm_btos(t_193.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_192.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_195)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_196 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_192)) as u64), ((__nm_btos(t_193)) as u64));
t_197 = __nm_cat(t_191, &*{t_196});
t_198 = k_std_str_lower_ascii_e68674d5(t_197);
t_199 = Big::S(0i64);
t_200 = Big::S(8i64);
t_201 = __nm_bofu(((__nm_sblen(&*{t_198.clone()})) as u128));
if (((__nm_blt(t_199.clone(), Big::S(0i64))) | (((__nm_blt(t_200.clone(), Big::S(0i64))) | (((__nm_blt(t_201.clone(), t_199.clone())) | (__nm_blt(__nm_bsub(t_201.clone(), t_199.clone()), t_200.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_202 = (((__nm_btos(t_199.clone())) as u64)).wrapping_add(((__nm_btos(t_200.clone())) as u64));
if ((((((__nm_sbound(&*{t_198.clone()}, ((__nm_btos(t_199.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_198.clone()}, t_202)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_203 = __nm_sslice(&*{t_198}, ((__nm_btos(t_199)) as u64), ((__nm_btos(t_200)) as u64));
t_204 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_205 = __nm_cat(t_203, &*{t_204});
t_206 = Big::S(0i64);
t_207 = Big::S(8i64);
t_208 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_206.clone(), Big::S(0i64))) | (((__nm_blt(t_207.clone(), Big::S(0i64))) | (((__nm_blt(t_208.clone(), t_206.clone())) | (__nm_blt(__nm_bsub(t_208.clone(), t_206.clone()), t_207.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_209 = (((__nm_btos(t_206.clone())) as u64)).wrapping_add(((__nm_btos(t_207.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_206.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_209)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_210 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_206)) as u64), ((__nm_btos(t_207)) as u64));
t_211 = Big::S(9i64);
t_212 = Big::S(4i64);
t_213 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_211.clone(), Big::S(0i64))) | (((__nm_blt(t_212.clone(), Big::S(0i64))) | (((__nm_blt(t_213.clone(), t_211.clone())) | (__nm_blt(__nm_bsub(t_213.clone(), t_211.clone()), t_212.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_214 = (((__nm_btos(t_211.clone())) as u64)).wrapping_add(((__nm_btos(t_212.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_211.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_214)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_215 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_211)) as u64), ((__nm_btos(t_212)) as u64));
t_216 = __nm_cat(t_210, &*{t_215});
t_217 = Big::S(14i64);
t_218 = Big::S(4i64);
t_219 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_217.clone(), Big::S(0i64))) | (((__nm_blt(t_218.clone(), Big::S(0i64))) | (((__nm_blt(t_219.clone(), t_217.clone())) | (__nm_blt(__nm_bsub(t_219.clone(), t_217.clone()), t_218.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_220 = (((__nm_btos(t_217.clone())) as u64)).wrapping_add(((__nm_btos(t_218.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_217.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_220)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_221 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_217)) as u64), ((__nm_btos(t_218)) as u64));
t_222 = __nm_cat(t_216, &*{t_221});
t_223 = Big::S(19i64);
t_224 = Big::S(4i64);
t_225 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_223.clone(), Big::S(0i64))) | (((__nm_blt(t_224.clone(), Big::S(0i64))) | (((__nm_blt(t_225.clone(), t_223.clone())) | (__nm_blt(__nm_bsub(t_225.clone(), t_223.clone()), t_224.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_226 = (((__nm_btos(t_223.clone())) as u64)).wrapping_add(((__nm_btos(t_224.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_223.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_226)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_227 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_223)) as u64), ((__nm_btos(t_224)) as u64));
t_228 = __nm_cat(t_222, &*{t_227});
t_229 = Big::S(24i64);
t_230 = Big::S(12i64);
t_231 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_229.clone(), Big::S(0i64))) | (((__nm_blt(t_230.clone(), Big::S(0i64))) | (((__nm_blt(t_231.clone(), t_229.clone())) | (__nm_blt(__nm_bsub(t_231.clone(), t_229.clone()), t_230.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_232 = (((__nm_btos(t_229.clone())) as u64)).wrapping_add(((__nm_btos(t_230.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_229.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_232)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_233 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_229)) as u64), ((__nm_btos(t_230)) as u64));
t_234 = __nm_cat(t_228, &*{t_233});
t_235 = k_std_str_lower_ascii_e68674d5(t_234);
t_236 = Big::S(8i64);
t_237 = Big::S(4i64);
t_238 = __nm_bofu(((__nm_sblen(&*{t_235.clone()})) as u128));
if (((__nm_blt(t_236.clone(), Big::S(0i64))) | (((__nm_blt(t_237.clone(), Big::S(0i64))) | (((__nm_blt(t_238.clone(), t_236.clone())) | (__nm_blt(__nm_bsub(t_238.clone(), t_236.clone()), t_237.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_239 = (((__nm_btos(t_236.clone())) as u64)).wrapping_add(((__nm_btos(t_237.clone())) as u64));
if ((((((__nm_sbound(&*{t_235.clone()}, ((__nm_btos(t_236.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_235.clone()}, t_239)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_240 = __nm_sslice(&*{t_235}, ((__nm_btos(t_236)) as u64), ((__nm_btos(t_237)) as u64));
t_241 = __nm_cat(t_205, &*{t_240});
t_242 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_243 = __nm_cat(t_241, &*{t_242});
t_244 = Big::S(0i64);
t_245 = Big::S(8i64);
t_246 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_244.clone(), Big::S(0i64))) | (((__nm_blt(t_245.clone(), Big::S(0i64))) | (((__nm_blt(t_246.clone(), t_244.clone())) | (__nm_blt(__nm_bsub(t_246.clone(), t_244.clone()), t_245.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_247 = (((__nm_btos(t_244.clone())) as u64)).wrapping_add(((__nm_btos(t_245.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_244.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_247)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_248 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_244)) as u64), ((__nm_btos(t_245)) as u64));
t_249 = Big::S(9i64);
t_250 = Big::S(4i64);
t_251 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_249.clone(), Big::S(0i64))) | (((__nm_blt(t_250.clone(), Big::S(0i64))) | (((__nm_blt(t_251.clone(), t_249.clone())) | (__nm_blt(__nm_bsub(t_251.clone(), t_249.clone()), t_250.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_252 = (((__nm_btos(t_249.clone())) as u64)).wrapping_add(((__nm_btos(t_250.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_249.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_252)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_253 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_249)) as u64), ((__nm_btos(t_250)) as u64));
t_254 = __nm_cat(t_248, &*{t_253});
t_255 = Big::S(14i64);
t_256 = Big::S(4i64);
t_257 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_255.clone(), Big::S(0i64))) | (((__nm_blt(t_256.clone(), Big::S(0i64))) | (((__nm_blt(t_257.clone(), t_255.clone())) | (__nm_blt(__nm_bsub(t_257.clone(), t_255.clone()), t_256.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_258 = (((__nm_btos(t_255.clone())) as u64)).wrapping_add(((__nm_btos(t_256.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_255.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_258)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_259 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_255)) as u64), ((__nm_btos(t_256)) as u64));
t_260 = __nm_cat(t_254, &*{t_259});
t_261 = Big::S(19i64);
t_262 = Big::S(4i64);
t_263 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_261.clone(), Big::S(0i64))) | (((__nm_blt(t_262.clone(), Big::S(0i64))) | (((__nm_blt(t_263.clone(), t_261.clone())) | (__nm_blt(__nm_bsub(t_263.clone(), t_261.clone()), t_262.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_264 = (((__nm_btos(t_261.clone())) as u64)).wrapping_add(((__nm_btos(t_262.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_261.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_264)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_265 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_261)) as u64), ((__nm_btos(t_262)) as u64));
t_266 = __nm_cat(t_260, &*{t_265});
t_267 = Big::S(24i64);
t_268 = Big::S(12i64);
t_269 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_267.clone(), Big::S(0i64))) | (((__nm_blt(t_268.clone(), Big::S(0i64))) | (((__nm_blt(t_269.clone(), t_267.clone())) | (__nm_blt(__nm_bsub(t_269.clone(), t_267.clone()), t_268.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_270 = (((__nm_btos(t_267.clone())) as u64)).wrapping_add(((__nm_btos(t_268.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_267.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_270)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_271 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_267)) as u64), ((__nm_btos(t_268)) as u64));
t_272 = __nm_cat(t_266, &*{t_271});
t_273 = k_std_str_lower_ascii_e68674d5(t_272);
t_274 = Big::S(12i64);
t_275 = Big::S(4i64);
t_276 = __nm_bofu(((__nm_sblen(&*{t_273.clone()})) as u128));
if (((__nm_blt(t_274.clone(), Big::S(0i64))) | (((__nm_blt(t_275.clone(), Big::S(0i64))) | (((__nm_blt(t_276.clone(), t_274.clone())) | (__nm_blt(__nm_bsub(t_276.clone(), t_274.clone()), t_275.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_277 = (((__nm_btos(t_274.clone())) as u64)).wrapping_add(((__nm_btos(t_275.clone())) as u64));
if ((((((__nm_sbound(&*{t_273.clone()}, ((__nm_btos(t_274.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_273.clone()}, t_277)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_278 = __nm_sslice(&*{t_273}, ((__nm_btos(t_274)) as u64), ((__nm_btos(t_275)) as u64));
t_279 = __nm_cat(t_243, &*{t_278});
t_280 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_281 = __nm_cat(t_279, &*{t_280});
t_282 = Big::S(0i64);
t_283 = Big::S(8i64);
t_284 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_282.clone(), Big::S(0i64))) | (((__nm_blt(t_283.clone(), Big::S(0i64))) | (((__nm_blt(t_284.clone(), t_282.clone())) | (__nm_blt(__nm_bsub(t_284.clone(), t_282.clone()), t_283.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_285 = (((__nm_btos(t_282.clone())) as u64)).wrapping_add(((__nm_btos(t_283.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_282.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_285)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_286 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_282)) as u64), ((__nm_btos(t_283)) as u64));
t_287 = Big::S(9i64);
t_288 = Big::S(4i64);
t_289 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_287.clone(), Big::S(0i64))) | (((__nm_blt(t_288.clone(), Big::S(0i64))) | (((__nm_blt(t_289.clone(), t_287.clone())) | (__nm_blt(__nm_bsub(t_289.clone(), t_287.clone()), t_288.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_290 = (((__nm_btos(t_287.clone())) as u64)).wrapping_add(((__nm_btos(t_288.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_287.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_290)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_291 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_287)) as u64), ((__nm_btos(t_288)) as u64));
t_292 = __nm_cat(t_286, &*{t_291});
t_293 = Big::S(14i64);
t_294 = Big::S(4i64);
t_295 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_293.clone(), Big::S(0i64))) | (((__nm_blt(t_294.clone(), Big::S(0i64))) | (((__nm_blt(t_295.clone(), t_293.clone())) | (__nm_blt(__nm_bsub(t_295.clone(), t_293.clone()), t_294.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_296 = (((__nm_btos(t_293.clone())) as u64)).wrapping_add(((__nm_btos(t_294.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_293.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_296)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_297 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_293)) as u64), ((__nm_btos(t_294)) as u64));
t_298 = __nm_cat(t_292, &*{t_297});
t_299 = Big::S(19i64);
t_300 = Big::S(4i64);
t_301 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_299.clone(), Big::S(0i64))) | (((__nm_blt(t_300.clone(), Big::S(0i64))) | (((__nm_blt(t_301.clone(), t_299.clone())) | (__nm_blt(__nm_bsub(t_301.clone(), t_299.clone()), t_300.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_302 = (((__nm_btos(t_299.clone())) as u64)).wrapping_add(((__nm_btos(t_300.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_299.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_302)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_303 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_299)) as u64), ((__nm_btos(t_300)) as u64));
t_304 = __nm_cat(t_298, &*{t_303});
t_305 = Big::S(24i64);
t_306 = Big::S(12i64);
t_307 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_305.clone(), Big::S(0i64))) | (((__nm_blt(t_306.clone(), Big::S(0i64))) | (((__nm_blt(t_307.clone(), t_305.clone())) | (__nm_blt(__nm_bsub(t_307.clone(), t_305.clone()), t_306.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_308 = (((__nm_btos(t_305.clone())) as u64)).wrapping_add(((__nm_btos(t_306.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_305.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_308)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_309 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_305)) as u64), ((__nm_btos(t_306)) as u64));
t_310 = __nm_cat(t_304, &*{t_309});
t_311 = k_std_str_lower_ascii_e68674d5(t_310);
t_312 = Big::S(16i64);
t_313 = Big::S(4i64);
t_314 = __nm_bofu(((__nm_sblen(&*{t_311.clone()})) as u128));
if (((__nm_blt(t_312.clone(), Big::S(0i64))) | (((__nm_blt(t_313.clone(), Big::S(0i64))) | (((__nm_blt(t_314.clone(), t_312.clone())) | (__nm_blt(__nm_bsub(t_314.clone(), t_312.clone()), t_313.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_315 = (((__nm_btos(t_312.clone())) as u64)).wrapping_add(((__nm_btos(t_313.clone())) as u64));
if ((((((__nm_sbound(&*{t_311.clone()}, ((__nm_btos(t_312.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_311.clone()}, t_315)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_316 = __nm_sslice(&*{t_311}, ((__nm_btos(t_312)) as u64), ((__nm_btos(t_313)) as u64));
t_317 = __nm_cat(t_281, &*{t_316});
t_318 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_319 = __nm_cat(t_317, &*{t_318});
t_320 = Big::S(0i64);
t_321 = Big::S(8i64);
t_322 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_320.clone(), Big::S(0i64))) | (((__nm_blt(t_321.clone(), Big::S(0i64))) | (((__nm_blt(t_322.clone(), t_320.clone())) | (__nm_blt(__nm_bsub(t_322.clone(), t_320.clone()), t_321.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_323 = (((__nm_btos(t_320.clone())) as u64)).wrapping_add(((__nm_btos(t_321.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_320.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_323)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_324 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_320)) as u64), ((__nm_btos(t_321)) as u64));
t_325 = Big::S(9i64);
t_326 = Big::S(4i64);
t_327 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_325.clone(), Big::S(0i64))) | (((__nm_blt(t_326.clone(), Big::S(0i64))) | (((__nm_blt(t_327.clone(), t_325.clone())) | (__nm_blt(__nm_bsub(t_327.clone(), t_325.clone()), t_326.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_328 = (((__nm_btos(t_325.clone())) as u64)).wrapping_add(((__nm_btos(t_326.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_325.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_328)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_329 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_325)) as u64), ((__nm_btos(t_326)) as u64));
t_330 = __nm_cat(t_324, &*{t_329});
t_331 = Big::S(14i64);
t_332 = Big::S(4i64);
t_333 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_331.clone(), Big::S(0i64))) | (((__nm_blt(t_332.clone(), Big::S(0i64))) | (((__nm_blt(t_333.clone(), t_331.clone())) | (__nm_blt(__nm_bsub(t_333.clone(), t_331.clone()), t_332.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_334 = (((__nm_btos(t_331.clone())) as u64)).wrapping_add(((__nm_btos(t_332.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_331.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_334)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_335 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_331)) as u64), ((__nm_btos(t_332)) as u64));
t_336 = __nm_cat(t_330, &*{t_335});
t_337 = Big::S(19i64);
t_338 = Big::S(4i64);
t_339 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_337.clone(), Big::S(0i64))) | (((__nm_blt(t_338.clone(), Big::S(0i64))) | (((__nm_blt(t_339.clone(), t_337.clone())) | (__nm_blt(__nm_bsub(t_339.clone(), t_337.clone()), t_338.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_340 = (((__nm_btos(t_337.clone())) as u64)).wrapping_add(((__nm_btos(t_338.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_337.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_340)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_341 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_337)) as u64), ((__nm_btos(t_338)) as u64));
t_342 = __nm_cat(t_336, &*{t_341});
t_343 = Big::S(24i64);
t_344 = Big::S(12i64);
t_345 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_343.clone(), Big::S(0i64))) | (((__nm_blt(t_344.clone(), Big::S(0i64))) | (((__nm_blt(t_345.clone(), t_343.clone())) | (__nm_blt(__nm_bsub(t_345.clone(), t_343.clone()), t_344.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_346 = (((__nm_btos(t_343.clone())) as u64)).wrapping_add(((__nm_btos(t_344.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_343.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_346)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_347 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_343)) as u64), ((__nm_btos(t_344)) as u64));
t_348 = __nm_cat(t_342, &*{t_347});
t_349 = k_std_str_lower_ascii_e68674d5(t_348);
t_350 = Big::S(20i64);
t_351 = Big::S(12i64);
t_352 = __nm_bofu(((__nm_sblen(&*{t_349.clone()})) as u128));
if (((__nm_blt(t_350.clone(), Big::S(0i64))) | (((__nm_blt(t_351.clone(), Big::S(0i64))) | (((__nm_blt(t_352.clone(), t_350.clone())) | (__nm_blt(__nm_bsub(t_352.clone(), t_350.clone()), t_351.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_353 = (((__nm_btos(t_350.clone())) as u64)).wrapping_add(((__nm_btos(t_351.clone())) as u64));
if ((((((__nm_sbound(&*{t_349.clone()}, ((__nm_btos(t_350.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_349.clone()}, t_353)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_354 = __nm_sslice(&*{t_349}, ((__nm_btos(t_350)) as u64), ((__nm_btos(t_351)) as u64));
t_355 = __nm_cat(t_319, &*{t_354});
r_356 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_355)) };
} else {
r_356 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
r_357 = r_356;
} else {
r_357 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
r_1271 = r_357;
} else {
t_358 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
t_359 = Big::S(38i64);
t_360 = __nm_beq(t_358, t_359);
if (t_360) != 0 {
t_361 = Big::S(0i64);
t_362 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_361.clone(), Big::S(0i64))) | (__nm_ble(t_362, t_361.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_363 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_361)) as u64));
t_364 = __nm_bofu(((t_363) as u128));
t_365 = Big::S(123i64);
t_366 = __nm_beq(t_364, t_365);
t_367 = Big::S(37i64);
t_368 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_367.clone(), Big::S(0i64))) | (__nm_ble(t_368, t_367.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_369 = __nm_sbat(&*{t_6.clone()}, ((__nm_btos(t_367)) as u64));
t_370 = __nm_bofu(((t_369) as u128));
t_371 = Big::S(125i64);
t_372 = __nm_beq(t_370, t_371);
t_373 = ((t_366) & (t_372));
if (t_373) != 0 {
t_374 = Big::S(1i64);
t_375 = Big::S(36i64);
t_376 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_374.clone(), Big::S(0i64))) | (((__nm_blt(t_375.clone(), Big::S(0i64))) | (((__nm_blt(t_376.clone(), t_374.clone())) | (__nm_blt(__nm_bsub(t_376.clone(), t_374.clone()), t_375.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_377 = (((__nm_btos(t_374.clone())) as u64)).wrapping_add(((__nm_btos(t_375.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_374.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_377)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_378 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_374)) as u64), ((__nm_btos(t_375)) as u64));
t_379 = Big::S(8i64);
t_380 = __nm_bofu(((__nm_sblen(&*{t_378.clone()})) as u128));
if (((__nm_blt(t_379.clone(), Big::S(0i64))) | (__nm_ble(t_380, t_379.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_381 = __nm_sbat(&*{t_378}, ((__nm_btos(t_379)) as u64));
t_382 = __nm_bofu(((t_381) as u128));
t_383 = Big::S(45i64);
t_384 = __nm_beq(t_382, t_383);
t_385 = Big::S(1i64);
t_386 = Big::S(36i64);
t_387 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_385.clone(), Big::S(0i64))) | (((__nm_blt(t_386.clone(), Big::S(0i64))) | (((__nm_blt(t_387.clone(), t_385.clone())) | (__nm_blt(__nm_bsub(t_387.clone(), t_385.clone()), t_386.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_388 = (((__nm_btos(t_385.clone())) as u64)).wrapping_add(((__nm_btos(t_386.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_385.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_388)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_389 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_385)) as u64), ((__nm_btos(t_386)) as u64));
t_390 = Big::S(13i64);
t_391 = __nm_bofu(((__nm_sblen(&*{t_389.clone()})) as u128));
if (((__nm_blt(t_390.clone(), Big::S(0i64))) | (__nm_ble(t_391, t_390.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_392 = __nm_sbat(&*{t_389}, ((__nm_btos(t_390)) as u64));
t_393 = __nm_bofu(((t_392) as u128));
t_394 = Big::S(45i64);
t_395 = __nm_beq(t_393, t_394);
t_396 = ((t_384) & (t_395));
t_397 = Big::S(1i64);
t_398 = Big::S(36i64);
t_399 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_397.clone(), Big::S(0i64))) | (((__nm_blt(t_398.clone(), Big::S(0i64))) | (((__nm_blt(t_399.clone(), t_397.clone())) | (__nm_blt(__nm_bsub(t_399.clone(), t_397.clone()), t_398.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_400 = (((__nm_btos(t_397.clone())) as u64)).wrapping_add(((__nm_btos(t_398.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_397.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_400)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_401 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_397)) as u64), ((__nm_btos(t_398)) as u64));
t_402 = Big::S(18i64);
t_403 = __nm_bofu(((__nm_sblen(&*{t_401.clone()})) as u128));
if (((__nm_blt(t_402.clone(), Big::S(0i64))) | (__nm_ble(t_403, t_402.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_404 = __nm_sbat(&*{t_401}, ((__nm_btos(t_402)) as u64));
t_405 = __nm_bofu(((t_404) as u128));
t_406 = Big::S(45i64);
t_407 = __nm_beq(t_405, t_406);
t_408 = ((t_396) & (t_407));
t_409 = Big::S(1i64);
t_410 = Big::S(36i64);
t_411 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_409.clone(), Big::S(0i64))) | (((__nm_blt(t_410.clone(), Big::S(0i64))) | (((__nm_blt(t_411.clone(), t_409.clone())) | (__nm_blt(__nm_bsub(t_411.clone(), t_409.clone()), t_410.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_412 = (((__nm_btos(t_409.clone())) as u64)).wrapping_add(((__nm_btos(t_410.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_409.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_412)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_413 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_409)) as u64), ((__nm_btos(t_410)) as u64));
t_414 = Big::S(23i64);
t_415 = __nm_bofu(((__nm_sblen(&*{t_413.clone()})) as u128));
if (((__nm_blt(t_414.clone(), Big::S(0i64))) | (__nm_ble(t_415, t_414.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_416 = __nm_sbat(&*{t_413}, ((__nm_btos(t_414)) as u64));
t_417 = __nm_bofu(((t_416) as u128));
t_418 = Big::S(45i64);
t_419 = __nm_beq(t_417, t_418);
t_420 = ((t_408) & (t_419));
if (t_420) != 0 {
t_444 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_421(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_445 = Big::S(1i64);
t_446 = Big::S(36i64);
t_447 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_445.clone(), Big::S(0i64))) | (((__nm_blt(t_446.clone(), Big::S(0i64))) | (((__nm_blt(t_447.clone(), t_445.clone())) | (__nm_blt(__nm_bsub(t_447.clone(), t_445.clone()), t_446.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_448 = (((__nm_btos(t_445.clone())) as u64)).wrapping_add(((__nm_btos(t_446.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_445.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_448)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_449 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_445)) as u64), ((__nm_btos(t_446)) as u64));
t_450 = Big::S(0i64);
t_451 = Big::S(8i64);
t_452 = __nm_bofu(((__nm_sblen(&*{t_449.clone()})) as u128));
if (((__nm_blt(t_450.clone(), Big::S(0i64))) | (((__nm_blt(t_451.clone(), Big::S(0i64))) | (((__nm_blt(t_452.clone(), t_450.clone())) | (__nm_blt(__nm_bsub(t_452.clone(), t_450.clone()), t_451.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_453 = (((__nm_btos(t_450.clone())) as u64)).wrapping_add(((__nm_btos(t_451.clone())) as u64));
if ((((((__nm_sbound(&*{t_449.clone()}, ((__nm_btos(t_450.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_449.clone()}, t_453)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_454 = __nm_sslice(&*{t_449}, ((__nm_btos(t_450)) as u64), ((__nm_btos(t_451)) as u64));
t_455 = Big::S(1i64);
t_456 = Big::S(36i64);
t_457 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_455.clone(), Big::S(0i64))) | (((__nm_blt(t_456.clone(), Big::S(0i64))) | (((__nm_blt(t_457.clone(), t_455.clone())) | (__nm_blt(__nm_bsub(t_457.clone(), t_455.clone()), t_456.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_458 = (((__nm_btos(t_455.clone())) as u64)).wrapping_add(((__nm_btos(t_456.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_455.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_458)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_459 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_455)) as u64), ((__nm_btos(t_456)) as u64));
t_460 = Big::S(9i64);
t_461 = Big::S(4i64);
t_462 = __nm_bofu(((__nm_sblen(&*{t_459.clone()})) as u128));
if (((__nm_blt(t_460.clone(), Big::S(0i64))) | (((__nm_blt(t_461.clone(), Big::S(0i64))) | (((__nm_blt(t_462.clone(), t_460.clone())) | (__nm_blt(__nm_bsub(t_462.clone(), t_460.clone()), t_461.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_463 = (((__nm_btos(t_460.clone())) as u64)).wrapping_add(((__nm_btos(t_461.clone())) as u64));
if ((((((__nm_sbound(&*{t_459.clone()}, ((__nm_btos(t_460.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_459.clone()}, t_463)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_464 = __nm_sslice(&*{t_459}, ((__nm_btos(t_460)) as u64), ((__nm_btos(t_461)) as u64));
t_465 = __nm_cat(t_454, &*{t_464});
t_466 = Big::S(1i64);
t_467 = Big::S(36i64);
t_468 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_466.clone(), Big::S(0i64))) | (((__nm_blt(t_467.clone(), Big::S(0i64))) | (((__nm_blt(t_468.clone(), t_466.clone())) | (__nm_blt(__nm_bsub(t_468.clone(), t_466.clone()), t_467.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_469 = (((__nm_btos(t_466.clone())) as u64)).wrapping_add(((__nm_btos(t_467.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_466.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_469)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_470 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_466)) as u64), ((__nm_btos(t_467)) as u64));
t_471 = Big::S(14i64);
t_472 = Big::S(4i64);
t_473 = __nm_bofu(((__nm_sblen(&*{t_470.clone()})) as u128));
if (((__nm_blt(t_471.clone(), Big::S(0i64))) | (((__nm_blt(t_472.clone(), Big::S(0i64))) | (((__nm_blt(t_473.clone(), t_471.clone())) | (__nm_blt(__nm_bsub(t_473.clone(), t_471.clone()), t_472.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_474 = (((__nm_btos(t_471.clone())) as u64)).wrapping_add(((__nm_btos(t_472.clone())) as u64));
if ((((((__nm_sbound(&*{t_470.clone()}, ((__nm_btos(t_471.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_470.clone()}, t_474)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_475 = __nm_sslice(&*{t_470}, ((__nm_btos(t_471)) as u64), ((__nm_btos(t_472)) as u64));
t_476 = __nm_cat(t_465, &*{t_475});
t_477 = Big::S(1i64);
t_478 = Big::S(36i64);
t_479 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_477.clone(), Big::S(0i64))) | (((__nm_blt(t_478.clone(), Big::S(0i64))) | (((__nm_blt(t_479.clone(), t_477.clone())) | (__nm_blt(__nm_bsub(t_479.clone(), t_477.clone()), t_478.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_480 = (((__nm_btos(t_477.clone())) as u64)).wrapping_add(((__nm_btos(t_478.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_477.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_480)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_481 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_477)) as u64), ((__nm_btos(t_478)) as u64));
t_482 = Big::S(19i64);
t_483 = Big::S(4i64);
t_484 = __nm_bofu(((__nm_sblen(&*{t_481.clone()})) as u128));
if (((__nm_blt(t_482.clone(), Big::S(0i64))) | (((__nm_blt(t_483.clone(), Big::S(0i64))) | (((__nm_blt(t_484.clone(), t_482.clone())) | (__nm_blt(__nm_bsub(t_484.clone(), t_482.clone()), t_483.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_485 = (((__nm_btos(t_482.clone())) as u64)).wrapping_add(((__nm_btos(t_483.clone())) as u64));
if ((((((__nm_sbound(&*{t_481.clone()}, ((__nm_btos(t_482.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_481.clone()}, t_485)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_486 = __nm_sslice(&*{t_481}, ((__nm_btos(t_482)) as u64), ((__nm_btos(t_483)) as u64));
t_487 = __nm_cat(t_476, &*{t_486});
t_488 = Big::S(1i64);
t_489 = Big::S(36i64);
t_490 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_488.clone(), Big::S(0i64))) | (((__nm_blt(t_489.clone(), Big::S(0i64))) | (((__nm_blt(t_490.clone(), t_488.clone())) | (__nm_blt(__nm_bsub(t_490.clone(), t_488.clone()), t_489.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_491 = (((__nm_btos(t_488.clone())) as u64)).wrapping_add(((__nm_btos(t_489.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_488.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_491)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_492 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_488)) as u64), ((__nm_btos(t_489)) as u64));
t_493 = Big::S(24i64);
t_494 = Big::S(12i64);
t_495 = __nm_bofu(((__nm_sblen(&*{t_492.clone()})) as u128));
if (((__nm_blt(t_493.clone(), Big::S(0i64))) | (((__nm_blt(t_494.clone(), Big::S(0i64))) | (((__nm_blt(t_495.clone(), t_493.clone())) | (__nm_blt(__nm_bsub(t_495.clone(), t_493.clone()), t_494.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_496 = (((__nm_btos(t_493.clone())) as u64)).wrapping_add(((__nm_btos(t_494.clone())) as u64));
if ((((((__nm_sbound(&*{t_492.clone()}, ((__nm_btos(t_493.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_492.clone()}, t_496)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_497 = __nm_sslice(&*{t_492}, ((__nm_btos(t_493)) as u64), ((__nm_btos(t_494)) as u64));
t_498 = __nm_cat(t_487, &*{t_497});
t_499 = k_std_str_bytes_33c0a508(t_498);
t_500 = k_std_array_all_2c953a97_u(t_444, t_499);
if (t_500) != 0 {
t_501 = Big::S(1i64);
t_502 = Big::S(36i64);
t_503 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_501.clone(), Big::S(0i64))) | (((__nm_blt(t_502.clone(), Big::S(0i64))) | (((__nm_blt(t_503.clone(), t_501.clone())) | (__nm_blt(__nm_bsub(t_503.clone(), t_501.clone()), t_502.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_504 = (((__nm_btos(t_501.clone())) as u64)).wrapping_add(((__nm_btos(t_502.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_501.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_504)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_505 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_501)) as u64), ((__nm_btos(t_502)) as u64));
t_506 = Big::S(0i64);
t_507 = Big::S(8i64);
t_508 = __nm_bofu(((__nm_sblen(&*{t_505.clone()})) as u128));
if (((__nm_blt(t_506.clone(), Big::S(0i64))) | (((__nm_blt(t_507.clone(), Big::S(0i64))) | (((__nm_blt(t_508.clone(), t_506.clone())) | (__nm_blt(__nm_bsub(t_508.clone(), t_506.clone()), t_507.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_509 = (((__nm_btos(t_506.clone())) as u64)).wrapping_add(((__nm_btos(t_507.clone())) as u64));
if ((((((__nm_sbound(&*{t_505.clone()}, ((__nm_btos(t_506.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_505.clone()}, t_509)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_510 = __nm_sslice(&*{t_505}, ((__nm_btos(t_506)) as u64), ((__nm_btos(t_507)) as u64));
t_511 = Big::S(1i64);
t_512 = Big::S(36i64);
t_513 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_511.clone(), Big::S(0i64))) | (((__nm_blt(t_512.clone(), Big::S(0i64))) | (((__nm_blt(t_513.clone(), t_511.clone())) | (__nm_blt(__nm_bsub(t_513.clone(), t_511.clone()), t_512.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_514 = (((__nm_btos(t_511.clone())) as u64)).wrapping_add(((__nm_btos(t_512.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_511.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_514)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_515 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_511)) as u64), ((__nm_btos(t_512)) as u64));
t_516 = Big::S(9i64);
t_517 = Big::S(4i64);
t_518 = __nm_bofu(((__nm_sblen(&*{t_515.clone()})) as u128));
if (((__nm_blt(t_516.clone(), Big::S(0i64))) | (((__nm_blt(t_517.clone(), Big::S(0i64))) | (((__nm_blt(t_518.clone(), t_516.clone())) | (__nm_blt(__nm_bsub(t_518.clone(), t_516.clone()), t_517.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_519 = (((__nm_btos(t_516.clone())) as u64)).wrapping_add(((__nm_btos(t_517.clone())) as u64));
if ((((((__nm_sbound(&*{t_515.clone()}, ((__nm_btos(t_516.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_515.clone()}, t_519)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_520 = __nm_sslice(&*{t_515}, ((__nm_btos(t_516)) as u64), ((__nm_btos(t_517)) as u64));
t_521 = __nm_cat(t_510, &*{t_520});
t_522 = Big::S(1i64);
t_523 = Big::S(36i64);
t_524 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_522.clone(), Big::S(0i64))) | (((__nm_blt(t_523.clone(), Big::S(0i64))) | (((__nm_blt(t_524.clone(), t_522.clone())) | (__nm_blt(__nm_bsub(t_524.clone(), t_522.clone()), t_523.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_525 = (((__nm_btos(t_522.clone())) as u64)).wrapping_add(((__nm_btos(t_523.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_522.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_525)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_526 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_522)) as u64), ((__nm_btos(t_523)) as u64));
t_527 = Big::S(14i64);
t_528 = Big::S(4i64);
t_529 = __nm_bofu(((__nm_sblen(&*{t_526.clone()})) as u128));
if (((__nm_blt(t_527.clone(), Big::S(0i64))) | (((__nm_blt(t_528.clone(), Big::S(0i64))) | (((__nm_blt(t_529.clone(), t_527.clone())) | (__nm_blt(__nm_bsub(t_529.clone(), t_527.clone()), t_528.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_530 = (((__nm_btos(t_527.clone())) as u64)).wrapping_add(((__nm_btos(t_528.clone())) as u64));
if ((((((__nm_sbound(&*{t_526.clone()}, ((__nm_btos(t_527.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_526.clone()}, t_530)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_531 = __nm_sslice(&*{t_526}, ((__nm_btos(t_527)) as u64), ((__nm_btos(t_528)) as u64));
t_532 = __nm_cat(t_521, &*{t_531});
t_533 = Big::S(1i64);
t_534 = Big::S(36i64);
t_535 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_533.clone(), Big::S(0i64))) | (((__nm_blt(t_534.clone(), Big::S(0i64))) | (((__nm_blt(t_535.clone(), t_533.clone())) | (__nm_blt(__nm_bsub(t_535.clone(), t_533.clone()), t_534.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_536 = (((__nm_btos(t_533.clone())) as u64)).wrapping_add(((__nm_btos(t_534.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_533.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_536)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_537 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_533)) as u64), ((__nm_btos(t_534)) as u64));
t_538 = Big::S(19i64);
t_539 = Big::S(4i64);
t_540 = __nm_bofu(((__nm_sblen(&*{t_537.clone()})) as u128));
if (((__nm_blt(t_538.clone(), Big::S(0i64))) | (((__nm_blt(t_539.clone(), Big::S(0i64))) | (((__nm_blt(t_540.clone(), t_538.clone())) | (__nm_blt(__nm_bsub(t_540.clone(), t_538.clone()), t_539.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_541 = (((__nm_btos(t_538.clone())) as u64)).wrapping_add(((__nm_btos(t_539.clone())) as u64));
if ((((((__nm_sbound(&*{t_537.clone()}, ((__nm_btos(t_538.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_537.clone()}, t_541)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_542 = __nm_sslice(&*{t_537}, ((__nm_btos(t_538)) as u64), ((__nm_btos(t_539)) as u64));
t_543 = __nm_cat(t_532, &*{t_542});
t_544 = Big::S(1i64);
t_545 = Big::S(36i64);
t_546 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_544.clone(), Big::S(0i64))) | (((__nm_blt(t_545.clone(), Big::S(0i64))) | (((__nm_blt(t_546.clone(), t_544.clone())) | (__nm_blt(__nm_bsub(t_546.clone(), t_544.clone()), t_545.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_547 = (((__nm_btos(t_544.clone())) as u64)).wrapping_add(((__nm_btos(t_545.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_544.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_547)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_548 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_544)) as u64), ((__nm_btos(t_545)) as u64));
t_549 = Big::S(24i64);
t_550 = Big::S(12i64);
t_551 = __nm_bofu(((__nm_sblen(&*{t_548.clone()})) as u128));
if (((__nm_blt(t_549.clone(), Big::S(0i64))) | (((__nm_blt(t_550.clone(), Big::S(0i64))) | (((__nm_blt(t_551.clone(), t_549.clone())) | (__nm_blt(__nm_bsub(t_551.clone(), t_549.clone()), t_550.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_552 = (((__nm_btos(t_549.clone())) as u64)).wrapping_add(((__nm_btos(t_550.clone())) as u64));
if ((((((__nm_sbound(&*{t_548.clone()}, ((__nm_btos(t_549.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_548.clone()}, t_552)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_553 = __nm_sslice(&*{t_548}, ((__nm_btos(t_549)) as u64), ((__nm_btos(t_550)) as u64));
t_554 = __nm_cat(t_543, &*{t_553});
t_555 = k_std_str_lower_ascii_e68674d5(t_554);
t_556 = Big::S(0i64);
t_557 = Big::S(8i64);
t_558 = __nm_bofu(((__nm_sblen(&*{t_555.clone()})) as u128));
if (((__nm_blt(t_556.clone(), Big::S(0i64))) | (((__nm_blt(t_557.clone(), Big::S(0i64))) | (((__nm_blt(t_558.clone(), t_556.clone())) | (__nm_blt(__nm_bsub(t_558.clone(), t_556.clone()), t_557.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_559 = (((__nm_btos(t_556.clone())) as u64)).wrapping_add(((__nm_btos(t_557.clone())) as u64));
if ((((((__nm_sbound(&*{t_555.clone()}, ((__nm_btos(t_556.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_555.clone()}, t_559)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_560 = __nm_sslice(&*{t_555}, ((__nm_btos(t_556)) as u64), ((__nm_btos(t_557)) as u64));
t_561 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_562 = __nm_cat(t_560, &*{t_561});
t_563 = Big::S(1i64);
t_564 = Big::S(36i64);
t_565 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_563.clone(), Big::S(0i64))) | (((__nm_blt(t_564.clone(), Big::S(0i64))) | (((__nm_blt(t_565.clone(), t_563.clone())) | (__nm_blt(__nm_bsub(t_565.clone(), t_563.clone()), t_564.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_566 = (((__nm_btos(t_563.clone())) as u64)).wrapping_add(((__nm_btos(t_564.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_563.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_566)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_567 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_563)) as u64), ((__nm_btos(t_564)) as u64));
t_568 = Big::S(0i64);
t_569 = Big::S(8i64);
t_570 = __nm_bofu(((__nm_sblen(&*{t_567.clone()})) as u128));
if (((__nm_blt(t_568.clone(), Big::S(0i64))) | (((__nm_blt(t_569.clone(), Big::S(0i64))) | (((__nm_blt(t_570.clone(), t_568.clone())) | (__nm_blt(__nm_bsub(t_570.clone(), t_568.clone()), t_569.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_571 = (((__nm_btos(t_568.clone())) as u64)).wrapping_add(((__nm_btos(t_569.clone())) as u64));
if ((((((__nm_sbound(&*{t_567.clone()}, ((__nm_btos(t_568.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_567.clone()}, t_571)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_572 = __nm_sslice(&*{t_567}, ((__nm_btos(t_568)) as u64), ((__nm_btos(t_569)) as u64));
t_573 = Big::S(1i64);
t_574 = Big::S(36i64);
t_575 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_573.clone(), Big::S(0i64))) | (((__nm_blt(t_574.clone(), Big::S(0i64))) | (((__nm_blt(t_575.clone(), t_573.clone())) | (__nm_blt(__nm_bsub(t_575.clone(), t_573.clone()), t_574.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_576 = (((__nm_btos(t_573.clone())) as u64)).wrapping_add(((__nm_btos(t_574.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_573.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_576)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_577 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_573)) as u64), ((__nm_btos(t_574)) as u64));
t_578 = Big::S(9i64);
t_579 = Big::S(4i64);
t_580 = __nm_bofu(((__nm_sblen(&*{t_577.clone()})) as u128));
if (((__nm_blt(t_578.clone(), Big::S(0i64))) | (((__nm_blt(t_579.clone(), Big::S(0i64))) | (((__nm_blt(t_580.clone(), t_578.clone())) | (__nm_blt(__nm_bsub(t_580.clone(), t_578.clone()), t_579.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_581 = (((__nm_btos(t_578.clone())) as u64)).wrapping_add(((__nm_btos(t_579.clone())) as u64));
if ((((((__nm_sbound(&*{t_577.clone()}, ((__nm_btos(t_578.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_577.clone()}, t_581)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_582 = __nm_sslice(&*{t_577}, ((__nm_btos(t_578)) as u64), ((__nm_btos(t_579)) as u64));
t_583 = __nm_cat(t_572, &*{t_582});
t_584 = Big::S(1i64);
t_585 = Big::S(36i64);
t_586 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_584.clone(), Big::S(0i64))) | (((__nm_blt(t_585.clone(), Big::S(0i64))) | (((__nm_blt(t_586.clone(), t_584.clone())) | (__nm_blt(__nm_bsub(t_586.clone(), t_584.clone()), t_585.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_587 = (((__nm_btos(t_584.clone())) as u64)).wrapping_add(((__nm_btos(t_585.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_584.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_587)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_588 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_584)) as u64), ((__nm_btos(t_585)) as u64));
t_589 = Big::S(14i64);
t_590 = Big::S(4i64);
t_591 = __nm_bofu(((__nm_sblen(&*{t_588.clone()})) as u128));
if (((__nm_blt(t_589.clone(), Big::S(0i64))) | (((__nm_blt(t_590.clone(), Big::S(0i64))) | (((__nm_blt(t_591.clone(), t_589.clone())) | (__nm_blt(__nm_bsub(t_591.clone(), t_589.clone()), t_590.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_592 = (((__nm_btos(t_589.clone())) as u64)).wrapping_add(((__nm_btos(t_590.clone())) as u64));
if ((((((__nm_sbound(&*{t_588.clone()}, ((__nm_btos(t_589.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_588.clone()}, t_592)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_593 = __nm_sslice(&*{t_588}, ((__nm_btos(t_589)) as u64), ((__nm_btos(t_590)) as u64));
t_594 = __nm_cat(t_583, &*{t_593});
t_595 = Big::S(1i64);
t_596 = Big::S(36i64);
t_597 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_595.clone(), Big::S(0i64))) | (((__nm_blt(t_596.clone(), Big::S(0i64))) | (((__nm_blt(t_597.clone(), t_595.clone())) | (__nm_blt(__nm_bsub(t_597.clone(), t_595.clone()), t_596.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_598 = (((__nm_btos(t_595.clone())) as u64)).wrapping_add(((__nm_btos(t_596.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_595.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_598)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_599 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_595)) as u64), ((__nm_btos(t_596)) as u64));
t_600 = Big::S(19i64);
t_601 = Big::S(4i64);
t_602 = __nm_bofu(((__nm_sblen(&*{t_599.clone()})) as u128));
if (((__nm_blt(t_600.clone(), Big::S(0i64))) | (((__nm_blt(t_601.clone(), Big::S(0i64))) | (((__nm_blt(t_602.clone(), t_600.clone())) | (__nm_blt(__nm_bsub(t_602.clone(), t_600.clone()), t_601.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_603 = (((__nm_btos(t_600.clone())) as u64)).wrapping_add(((__nm_btos(t_601.clone())) as u64));
if ((((((__nm_sbound(&*{t_599.clone()}, ((__nm_btos(t_600.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_599.clone()}, t_603)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_604 = __nm_sslice(&*{t_599}, ((__nm_btos(t_600)) as u64), ((__nm_btos(t_601)) as u64));
t_605 = __nm_cat(t_594, &*{t_604});
t_606 = Big::S(1i64);
t_607 = Big::S(36i64);
t_608 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_606.clone(), Big::S(0i64))) | (((__nm_blt(t_607.clone(), Big::S(0i64))) | (((__nm_blt(t_608.clone(), t_606.clone())) | (__nm_blt(__nm_bsub(t_608.clone(), t_606.clone()), t_607.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_609 = (((__nm_btos(t_606.clone())) as u64)).wrapping_add(((__nm_btos(t_607.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_606.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_609)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_610 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_606)) as u64), ((__nm_btos(t_607)) as u64));
t_611 = Big::S(24i64);
t_612 = Big::S(12i64);
t_613 = __nm_bofu(((__nm_sblen(&*{t_610.clone()})) as u128));
if (((__nm_blt(t_611.clone(), Big::S(0i64))) | (((__nm_blt(t_612.clone(), Big::S(0i64))) | (((__nm_blt(t_613.clone(), t_611.clone())) | (__nm_blt(__nm_bsub(t_613.clone(), t_611.clone()), t_612.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_614 = (((__nm_btos(t_611.clone())) as u64)).wrapping_add(((__nm_btos(t_612.clone())) as u64));
if ((((((__nm_sbound(&*{t_610.clone()}, ((__nm_btos(t_611.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_610.clone()}, t_614)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_615 = __nm_sslice(&*{t_610}, ((__nm_btos(t_611)) as u64), ((__nm_btos(t_612)) as u64));
t_616 = __nm_cat(t_605, &*{t_615});
t_617 = k_std_str_lower_ascii_e68674d5(t_616);
t_618 = Big::S(8i64);
t_619 = Big::S(4i64);
t_620 = __nm_bofu(((__nm_sblen(&*{t_617.clone()})) as u128));
if (((__nm_blt(t_618.clone(), Big::S(0i64))) | (((__nm_blt(t_619.clone(), Big::S(0i64))) | (((__nm_blt(t_620.clone(), t_618.clone())) | (__nm_blt(__nm_bsub(t_620.clone(), t_618.clone()), t_619.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_621 = (((__nm_btos(t_618.clone())) as u64)).wrapping_add(((__nm_btos(t_619.clone())) as u64));
if ((((((__nm_sbound(&*{t_617.clone()}, ((__nm_btos(t_618.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_617.clone()}, t_621)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_622 = __nm_sslice(&*{t_617}, ((__nm_btos(t_618)) as u64), ((__nm_btos(t_619)) as u64));
t_623 = __nm_cat(t_562, &*{t_622});
t_624 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_625 = __nm_cat(t_623, &*{t_624});
t_626 = Big::S(1i64);
t_627 = Big::S(36i64);
t_628 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_626.clone(), Big::S(0i64))) | (((__nm_blt(t_627.clone(), Big::S(0i64))) | (((__nm_blt(t_628.clone(), t_626.clone())) | (__nm_blt(__nm_bsub(t_628.clone(), t_626.clone()), t_627.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_629 = (((__nm_btos(t_626.clone())) as u64)).wrapping_add(((__nm_btos(t_627.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_626.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_629)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_630 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_626)) as u64), ((__nm_btos(t_627)) as u64));
t_631 = Big::S(0i64);
t_632 = Big::S(8i64);
t_633 = __nm_bofu(((__nm_sblen(&*{t_630.clone()})) as u128));
if (((__nm_blt(t_631.clone(), Big::S(0i64))) | (((__nm_blt(t_632.clone(), Big::S(0i64))) | (((__nm_blt(t_633.clone(), t_631.clone())) | (__nm_blt(__nm_bsub(t_633.clone(), t_631.clone()), t_632.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_634 = (((__nm_btos(t_631.clone())) as u64)).wrapping_add(((__nm_btos(t_632.clone())) as u64));
if ((((((__nm_sbound(&*{t_630.clone()}, ((__nm_btos(t_631.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_630.clone()}, t_634)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_635 = __nm_sslice(&*{t_630}, ((__nm_btos(t_631)) as u64), ((__nm_btos(t_632)) as u64));
t_636 = Big::S(1i64);
t_637 = Big::S(36i64);
t_638 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_636.clone(), Big::S(0i64))) | (((__nm_blt(t_637.clone(), Big::S(0i64))) | (((__nm_blt(t_638.clone(), t_636.clone())) | (__nm_blt(__nm_bsub(t_638.clone(), t_636.clone()), t_637.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_639 = (((__nm_btos(t_636.clone())) as u64)).wrapping_add(((__nm_btos(t_637.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_636.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_639)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_640 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_636)) as u64), ((__nm_btos(t_637)) as u64));
t_641 = Big::S(9i64);
t_642 = Big::S(4i64);
t_643 = __nm_bofu(((__nm_sblen(&*{t_640.clone()})) as u128));
if (((__nm_blt(t_641.clone(), Big::S(0i64))) | (((__nm_blt(t_642.clone(), Big::S(0i64))) | (((__nm_blt(t_643.clone(), t_641.clone())) | (__nm_blt(__nm_bsub(t_643.clone(), t_641.clone()), t_642.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_644 = (((__nm_btos(t_641.clone())) as u64)).wrapping_add(((__nm_btos(t_642.clone())) as u64));
if ((((((__nm_sbound(&*{t_640.clone()}, ((__nm_btos(t_641.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_640.clone()}, t_644)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_645 = __nm_sslice(&*{t_640}, ((__nm_btos(t_641)) as u64), ((__nm_btos(t_642)) as u64));
t_646 = __nm_cat(t_635, &*{t_645});
t_647 = Big::S(1i64);
t_648 = Big::S(36i64);
t_649 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_647.clone(), Big::S(0i64))) | (((__nm_blt(t_648.clone(), Big::S(0i64))) | (((__nm_blt(t_649.clone(), t_647.clone())) | (__nm_blt(__nm_bsub(t_649.clone(), t_647.clone()), t_648.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_650 = (((__nm_btos(t_647.clone())) as u64)).wrapping_add(((__nm_btos(t_648.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_647.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_650)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_651 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_647)) as u64), ((__nm_btos(t_648)) as u64));
t_652 = Big::S(14i64);
t_653 = Big::S(4i64);
t_654 = __nm_bofu(((__nm_sblen(&*{t_651.clone()})) as u128));
if (((__nm_blt(t_652.clone(), Big::S(0i64))) | (((__nm_blt(t_653.clone(), Big::S(0i64))) | (((__nm_blt(t_654.clone(), t_652.clone())) | (__nm_blt(__nm_bsub(t_654.clone(), t_652.clone()), t_653.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_655 = (((__nm_btos(t_652.clone())) as u64)).wrapping_add(((__nm_btos(t_653.clone())) as u64));
if ((((((__nm_sbound(&*{t_651.clone()}, ((__nm_btos(t_652.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_651.clone()}, t_655)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_656 = __nm_sslice(&*{t_651}, ((__nm_btos(t_652)) as u64), ((__nm_btos(t_653)) as u64));
t_657 = __nm_cat(t_646, &*{t_656});
t_658 = Big::S(1i64);
t_659 = Big::S(36i64);
t_660 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_658.clone(), Big::S(0i64))) | (((__nm_blt(t_659.clone(), Big::S(0i64))) | (((__nm_blt(t_660.clone(), t_658.clone())) | (__nm_blt(__nm_bsub(t_660.clone(), t_658.clone()), t_659.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_661 = (((__nm_btos(t_658.clone())) as u64)).wrapping_add(((__nm_btos(t_659.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_658.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_661)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_662 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_658)) as u64), ((__nm_btos(t_659)) as u64));
t_663 = Big::S(19i64);
t_664 = Big::S(4i64);
t_665 = __nm_bofu(((__nm_sblen(&*{t_662.clone()})) as u128));
if (((__nm_blt(t_663.clone(), Big::S(0i64))) | (((__nm_blt(t_664.clone(), Big::S(0i64))) | (((__nm_blt(t_665.clone(), t_663.clone())) | (__nm_blt(__nm_bsub(t_665.clone(), t_663.clone()), t_664.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_666 = (((__nm_btos(t_663.clone())) as u64)).wrapping_add(((__nm_btos(t_664.clone())) as u64));
if ((((((__nm_sbound(&*{t_662.clone()}, ((__nm_btos(t_663.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_662.clone()}, t_666)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_667 = __nm_sslice(&*{t_662}, ((__nm_btos(t_663)) as u64), ((__nm_btos(t_664)) as u64));
t_668 = __nm_cat(t_657, &*{t_667});
t_669 = Big::S(1i64);
t_670 = Big::S(36i64);
t_671 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_669.clone(), Big::S(0i64))) | (((__nm_blt(t_670.clone(), Big::S(0i64))) | (((__nm_blt(t_671.clone(), t_669.clone())) | (__nm_blt(__nm_bsub(t_671.clone(), t_669.clone()), t_670.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_672 = (((__nm_btos(t_669.clone())) as u64)).wrapping_add(((__nm_btos(t_670.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_669.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_672)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_673 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_669)) as u64), ((__nm_btos(t_670)) as u64));
t_674 = Big::S(24i64);
t_675 = Big::S(12i64);
t_676 = __nm_bofu(((__nm_sblen(&*{t_673.clone()})) as u128));
if (((__nm_blt(t_674.clone(), Big::S(0i64))) | (((__nm_blt(t_675.clone(), Big::S(0i64))) | (((__nm_blt(t_676.clone(), t_674.clone())) | (__nm_blt(__nm_bsub(t_676.clone(), t_674.clone()), t_675.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_677 = (((__nm_btos(t_674.clone())) as u64)).wrapping_add(((__nm_btos(t_675.clone())) as u64));
if ((((((__nm_sbound(&*{t_673.clone()}, ((__nm_btos(t_674.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_673.clone()}, t_677)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_678 = __nm_sslice(&*{t_673}, ((__nm_btos(t_674)) as u64), ((__nm_btos(t_675)) as u64));
t_679 = __nm_cat(t_668, &*{t_678});
t_680 = k_std_str_lower_ascii_e68674d5(t_679);
t_681 = Big::S(12i64);
t_682 = Big::S(4i64);
t_683 = __nm_bofu(((__nm_sblen(&*{t_680.clone()})) as u128));
if (((__nm_blt(t_681.clone(), Big::S(0i64))) | (((__nm_blt(t_682.clone(), Big::S(0i64))) | (((__nm_blt(t_683.clone(), t_681.clone())) | (__nm_blt(__nm_bsub(t_683.clone(), t_681.clone()), t_682.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_684 = (((__nm_btos(t_681.clone())) as u64)).wrapping_add(((__nm_btos(t_682.clone())) as u64));
if ((((((__nm_sbound(&*{t_680.clone()}, ((__nm_btos(t_681.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_680.clone()}, t_684)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_685 = __nm_sslice(&*{t_680}, ((__nm_btos(t_681)) as u64), ((__nm_btos(t_682)) as u64));
t_686 = __nm_cat(t_625, &*{t_685});
t_687 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_688 = __nm_cat(t_686, &*{t_687});
t_689 = Big::S(1i64);
t_690 = Big::S(36i64);
t_691 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_689.clone(), Big::S(0i64))) | (((__nm_blt(t_690.clone(), Big::S(0i64))) | (((__nm_blt(t_691.clone(), t_689.clone())) | (__nm_blt(__nm_bsub(t_691.clone(), t_689.clone()), t_690.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_692 = (((__nm_btos(t_689.clone())) as u64)).wrapping_add(((__nm_btos(t_690.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_689.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_692)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_693 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_689)) as u64), ((__nm_btos(t_690)) as u64));
t_694 = Big::S(0i64);
t_695 = Big::S(8i64);
t_696 = __nm_bofu(((__nm_sblen(&*{t_693.clone()})) as u128));
if (((__nm_blt(t_694.clone(), Big::S(0i64))) | (((__nm_blt(t_695.clone(), Big::S(0i64))) | (((__nm_blt(t_696.clone(), t_694.clone())) | (__nm_blt(__nm_bsub(t_696.clone(), t_694.clone()), t_695.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_697 = (((__nm_btos(t_694.clone())) as u64)).wrapping_add(((__nm_btos(t_695.clone())) as u64));
if ((((((__nm_sbound(&*{t_693.clone()}, ((__nm_btos(t_694.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_693.clone()}, t_697)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_698 = __nm_sslice(&*{t_693}, ((__nm_btos(t_694)) as u64), ((__nm_btos(t_695)) as u64));
t_699 = Big::S(1i64);
t_700 = Big::S(36i64);
t_701 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_699.clone(), Big::S(0i64))) | (((__nm_blt(t_700.clone(), Big::S(0i64))) | (((__nm_blt(t_701.clone(), t_699.clone())) | (__nm_blt(__nm_bsub(t_701.clone(), t_699.clone()), t_700.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_702 = (((__nm_btos(t_699.clone())) as u64)).wrapping_add(((__nm_btos(t_700.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_699.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_702)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_703 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_699)) as u64), ((__nm_btos(t_700)) as u64));
t_704 = Big::S(9i64);
t_705 = Big::S(4i64);
t_706 = __nm_bofu(((__nm_sblen(&*{t_703.clone()})) as u128));
if (((__nm_blt(t_704.clone(), Big::S(0i64))) | (((__nm_blt(t_705.clone(), Big::S(0i64))) | (((__nm_blt(t_706.clone(), t_704.clone())) | (__nm_blt(__nm_bsub(t_706.clone(), t_704.clone()), t_705.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_707 = (((__nm_btos(t_704.clone())) as u64)).wrapping_add(((__nm_btos(t_705.clone())) as u64));
if ((((((__nm_sbound(&*{t_703.clone()}, ((__nm_btos(t_704.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_703.clone()}, t_707)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_708 = __nm_sslice(&*{t_703}, ((__nm_btos(t_704)) as u64), ((__nm_btos(t_705)) as u64));
t_709 = __nm_cat(t_698, &*{t_708});
t_710 = Big::S(1i64);
t_711 = Big::S(36i64);
t_712 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_710.clone(), Big::S(0i64))) | (((__nm_blt(t_711.clone(), Big::S(0i64))) | (((__nm_blt(t_712.clone(), t_710.clone())) | (__nm_blt(__nm_bsub(t_712.clone(), t_710.clone()), t_711.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_713 = (((__nm_btos(t_710.clone())) as u64)).wrapping_add(((__nm_btos(t_711.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_710.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_713)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_714 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_710)) as u64), ((__nm_btos(t_711)) as u64));
t_715 = Big::S(14i64);
t_716 = Big::S(4i64);
t_717 = __nm_bofu(((__nm_sblen(&*{t_714.clone()})) as u128));
if (((__nm_blt(t_715.clone(), Big::S(0i64))) | (((__nm_blt(t_716.clone(), Big::S(0i64))) | (((__nm_blt(t_717.clone(), t_715.clone())) | (__nm_blt(__nm_bsub(t_717.clone(), t_715.clone()), t_716.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_718 = (((__nm_btos(t_715.clone())) as u64)).wrapping_add(((__nm_btos(t_716.clone())) as u64));
if ((((((__nm_sbound(&*{t_714.clone()}, ((__nm_btos(t_715.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_714.clone()}, t_718)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_719 = __nm_sslice(&*{t_714}, ((__nm_btos(t_715)) as u64), ((__nm_btos(t_716)) as u64));
t_720 = __nm_cat(t_709, &*{t_719});
t_721 = Big::S(1i64);
t_722 = Big::S(36i64);
t_723 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_721.clone(), Big::S(0i64))) | (((__nm_blt(t_722.clone(), Big::S(0i64))) | (((__nm_blt(t_723.clone(), t_721.clone())) | (__nm_blt(__nm_bsub(t_723.clone(), t_721.clone()), t_722.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_724 = (((__nm_btos(t_721.clone())) as u64)).wrapping_add(((__nm_btos(t_722.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_721.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_724)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_725 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_721)) as u64), ((__nm_btos(t_722)) as u64));
t_726 = Big::S(19i64);
t_727 = Big::S(4i64);
t_728 = __nm_bofu(((__nm_sblen(&*{t_725.clone()})) as u128));
if (((__nm_blt(t_726.clone(), Big::S(0i64))) | (((__nm_blt(t_727.clone(), Big::S(0i64))) | (((__nm_blt(t_728.clone(), t_726.clone())) | (__nm_blt(__nm_bsub(t_728.clone(), t_726.clone()), t_727.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_729 = (((__nm_btos(t_726.clone())) as u64)).wrapping_add(((__nm_btos(t_727.clone())) as u64));
if ((((((__nm_sbound(&*{t_725.clone()}, ((__nm_btos(t_726.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_725.clone()}, t_729)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_730 = __nm_sslice(&*{t_725}, ((__nm_btos(t_726)) as u64), ((__nm_btos(t_727)) as u64));
t_731 = __nm_cat(t_720, &*{t_730});
t_732 = Big::S(1i64);
t_733 = Big::S(36i64);
t_734 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_732.clone(), Big::S(0i64))) | (((__nm_blt(t_733.clone(), Big::S(0i64))) | (((__nm_blt(t_734.clone(), t_732.clone())) | (__nm_blt(__nm_bsub(t_734.clone(), t_732.clone()), t_733.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_735 = (((__nm_btos(t_732.clone())) as u64)).wrapping_add(((__nm_btos(t_733.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_732.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_735)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_736 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_732)) as u64), ((__nm_btos(t_733)) as u64));
t_737 = Big::S(24i64);
t_738 = Big::S(12i64);
t_739 = __nm_bofu(((__nm_sblen(&*{t_736.clone()})) as u128));
if (((__nm_blt(t_737.clone(), Big::S(0i64))) | (((__nm_blt(t_738.clone(), Big::S(0i64))) | (((__nm_blt(t_739.clone(), t_737.clone())) | (__nm_blt(__nm_bsub(t_739.clone(), t_737.clone()), t_738.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_740 = (((__nm_btos(t_737.clone())) as u64)).wrapping_add(((__nm_btos(t_738.clone())) as u64));
if ((((((__nm_sbound(&*{t_736.clone()}, ((__nm_btos(t_737.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_736.clone()}, t_740)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_741 = __nm_sslice(&*{t_736}, ((__nm_btos(t_737)) as u64), ((__nm_btos(t_738)) as u64));
t_742 = __nm_cat(t_731, &*{t_741});
t_743 = k_std_str_lower_ascii_e68674d5(t_742);
t_744 = Big::S(16i64);
t_745 = Big::S(4i64);
t_746 = __nm_bofu(((__nm_sblen(&*{t_743.clone()})) as u128));
if (((__nm_blt(t_744.clone(), Big::S(0i64))) | (((__nm_blt(t_745.clone(), Big::S(0i64))) | (((__nm_blt(t_746.clone(), t_744.clone())) | (__nm_blt(__nm_bsub(t_746.clone(), t_744.clone()), t_745.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_747 = (((__nm_btos(t_744.clone())) as u64)).wrapping_add(((__nm_btos(t_745.clone())) as u64));
if ((((((__nm_sbound(&*{t_743.clone()}, ((__nm_btos(t_744.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_743.clone()}, t_747)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_748 = __nm_sslice(&*{t_743}, ((__nm_btos(t_744)) as u64), ((__nm_btos(t_745)) as u64));
t_749 = __nm_cat(t_688, &*{t_748});
t_750 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_751 = __nm_cat(t_749, &*{t_750});
t_752 = Big::S(1i64);
t_753 = Big::S(36i64);
t_754 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_752.clone(), Big::S(0i64))) | (((__nm_blt(t_753.clone(), Big::S(0i64))) | (((__nm_blt(t_754.clone(), t_752.clone())) | (__nm_blt(__nm_bsub(t_754.clone(), t_752.clone()), t_753.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_755 = (((__nm_btos(t_752.clone())) as u64)).wrapping_add(((__nm_btos(t_753.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_752.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_755)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_756 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_752)) as u64), ((__nm_btos(t_753)) as u64));
t_757 = Big::S(0i64);
t_758 = Big::S(8i64);
t_759 = __nm_bofu(((__nm_sblen(&*{t_756.clone()})) as u128));
if (((__nm_blt(t_757.clone(), Big::S(0i64))) | (((__nm_blt(t_758.clone(), Big::S(0i64))) | (((__nm_blt(t_759.clone(), t_757.clone())) | (__nm_blt(__nm_bsub(t_759.clone(), t_757.clone()), t_758.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_760 = (((__nm_btos(t_757.clone())) as u64)).wrapping_add(((__nm_btos(t_758.clone())) as u64));
if ((((((__nm_sbound(&*{t_756.clone()}, ((__nm_btos(t_757.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_756.clone()}, t_760)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_761 = __nm_sslice(&*{t_756}, ((__nm_btos(t_757)) as u64), ((__nm_btos(t_758)) as u64));
t_762 = Big::S(1i64);
t_763 = Big::S(36i64);
t_764 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_762.clone(), Big::S(0i64))) | (((__nm_blt(t_763.clone(), Big::S(0i64))) | (((__nm_blt(t_764.clone(), t_762.clone())) | (__nm_blt(__nm_bsub(t_764.clone(), t_762.clone()), t_763.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_765 = (((__nm_btos(t_762.clone())) as u64)).wrapping_add(((__nm_btos(t_763.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_762.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_765)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_766 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_762)) as u64), ((__nm_btos(t_763)) as u64));
t_767 = Big::S(9i64);
t_768 = Big::S(4i64);
t_769 = __nm_bofu(((__nm_sblen(&*{t_766.clone()})) as u128));
if (((__nm_blt(t_767.clone(), Big::S(0i64))) | (((__nm_blt(t_768.clone(), Big::S(0i64))) | (((__nm_blt(t_769.clone(), t_767.clone())) | (__nm_blt(__nm_bsub(t_769.clone(), t_767.clone()), t_768.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_770 = (((__nm_btos(t_767.clone())) as u64)).wrapping_add(((__nm_btos(t_768.clone())) as u64));
if ((((((__nm_sbound(&*{t_766.clone()}, ((__nm_btos(t_767.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_766.clone()}, t_770)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_771 = __nm_sslice(&*{t_766}, ((__nm_btos(t_767)) as u64), ((__nm_btos(t_768)) as u64));
t_772 = __nm_cat(t_761, &*{t_771});
t_773 = Big::S(1i64);
t_774 = Big::S(36i64);
t_775 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_773.clone(), Big::S(0i64))) | (((__nm_blt(t_774.clone(), Big::S(0i64))) | (((__nm_blt(t_775.clone(), t_773.clone())) | (__nm_blt(__nm_bsub(t_775.clone(), t_773.clone()), t_774.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_776 = (((__nm_btos(t_773.clone())) as u64)).wrapping_add(((__nm_btos(t_774.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_773.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_776)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_777 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_773)) as u64), ((__nm_btos(t_774)) as u64));
t_778 = Big::S(14i64);
t_779 = Big::S(4i64);
t_780 = __nm_bofu(((__nm_sblen(&*{t_777.clone()})) as u128));
if (((__nm_blt(t_778.clone(), Big::S(0i64))) | (((__nm_blt(t_779.clone(), Big::S(0i64))) | (((__nm_blt(t_780.clone(), t_778.clone())) | (__nm_blt(__nm_bsub(t_780.clone(), t_778.clone()), t_779.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_781 = (((__nm_btos(t_778.clone())) as u64)).wrapping_add(((__nm_btos(t_779.clone())) as u64));
if ((((((__nm_sbound(&*{t_777.clone()}, ((__nm_btos(t_778.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_777.clone()}, t_781)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_782 = __nm_sslice(&*{t_777}, ((__nm_btos(t_778)) as u64), ((__nm_btos(t_779)) as u64));
t_783 = __nm_cat(t_772, &*{t_782});
t_784 = Big::S(1i64);
t_785 = Big::S(36i64);
t_786 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_784.clone(), Big::S(0i64))) | (((__nm_blt(t_785.clone(), Big::S(0i64))) | (((__nm_blt(t_786.clone(), t_784.clone())) | (__nm_blt(__nm_bsub(t_786.clone(), t_784.clone()), t_785.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_787 = (((__nm_btos(t_784.clone())) as u64)).wrapping_add(((__nm_btos(t_785.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_784.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_787)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_788 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_784)) as u64), ((__nm_btos(t_785)) as u64));
t_789 = Big::S(19i64);
t_790 = Big::S(4i64);
t_791 = __nm_bofu(((__nm_sblen(&*{t_788.clone()})) as u128));
if (((__nm_blt(t_789.clone(), Big::S(0i64))) | (((__nm_blt(t_790.clone(), Big::S(0i64))) | (((__nm_blt(t_791.clone(), t_789.clone())) | (__nm_blt(__nm_bsub(t_791.clone(), t_789.clone()), t_790.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_792 = (((__nm_btos(t_789.clone())) as u64)).wrapping_add(((__nm_btos(t_790.clone())) as u64));
if ((((((__nm_sbound(&*{t_788.clone()}, ((__nm_btos(t_789.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_788.clone()}, t_792)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_793 = __nm_sslice(&*{t_788}, ((__nm_btos(t_789)) as u64), ((__nm_btos(t_790)) as u64));
t_794 = __nm_cat(t_783, &*{t_793});
t_795 = Big::S(1i64);
t_796 = Big::S(36i64);
t_797 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_795.clone(), Big::S(0i64))) | (((__nm_blt(t_796.clone(), Big::S(0i64))) | (((__nm_blt(t_797.clone(), t_795.clone())) | (__nm_blt(__nm_bsub(t_797.clone(), t_795.clone()), t_796.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_798 = (((__nm_btos(t_795.clone())) as u64)).wrapping_add(((__nm_btos(t_796.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_795.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_798)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_799 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_795)) as u64), ((__nm_btos(t_796)) as u64));
t_800 = Big::S(24i64);
t_801 = Big::S(12i64);
t_802 = __nm_bofu(((__nm_sblen(&*{t_799.clone()})) as u128));
if (((__nm_blt(t_800.clone(), Big::S(0i64))) | (((__nm_blt(t_801.clone(), Big::S(0i64))) | (((__nm_blt(t_802.clone(), t_800.clone())) | (__nm_blt(__nm_bsub(t_802.clone(), t_800.clone()), t_801.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_803 = (((__nm_btos(t_800.clone())) as u64)).wrapping_add(((__nm_btos(t_801.clone())) as u64));
if ((((((__nm_sbound(&*{t_799.clone()}, ((__nm_btos(t_800.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_799.clone()}, t_803)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_804 = __nm_sslice(&*{t_799}, ((__nm_btos(t_800)) as u64), ((__nm_btos(t_801)) as u64));
t_805 = __nm_cat(t_794, &*{t_804});
t_806 = k_std_str_lower_ascii_e68674d5(t_805);
t_807 = Big::S(20i64);
t_808 = Big::S(12i64);
t_809 = __nm_bofu(((__nm_sblen(&*{t_806.clone()})) as u128));
if (((__nm_blt(t_807.clone(), Big::S(0i64))) | (((__nm_blt(t_808.clone(), Big::S(0i64))) | (((__nm_blt(t_809.clone(), t_807.clone())) | (__nm_blt(__nm_bsub(t_809.clone(), t_807.clone()), t_808.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_810 = (((__nm_btos(t_807.clone())) as u64)).wrapping_add(((__nm_btos(t_808.clone())) as u64));
if ((((((__nm_sbound(&*{t_806.clone()}, ((__nm_btos(t_807.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_806.clone()}, t_810)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_811 = __nm_sslice(&*{t_806}, ((__nm_btos(t_807)) as u64), ((__nm_btos(t_808)) as u64));
t_812 = __nm_cat(t_751, &*{t_811});
r_813 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_812)) };
} else {
r_813 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
r_814 = r_813;
} else {
r_814 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
r_815 = r_814;
} else {
r_815 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
r_1270 = r_815;
} else {
t_816 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
t_817 = Big::S(45i64);
t_818 = __nm_beq(t_816, t_817);
if (t_818) != 0 {
t_819 = Big::S(0i64);
t_820 = Big::S(9i64);
t_821 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_819.clone(), Big::S(0i64))) | (((__nm_blt(t_820.clone(), Big::S(0i64))) | (((__nm_blt(t_821.clone(), t_819.clone())) | (__nm_blt(__nm_bsub(t_821.clone(), t_819.clone()), t_820.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_822 = (((__nm_btos(t_819.clone())) as u64)).wrapping_add(((__nm_btos(t_820.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_819.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_822)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_823 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_819)) as u64), ((__nm_btos(t_820)) as u64));
t_824 = k_std_str_lower_ascii_e68674d5(t_823);
t_825 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k85ce831a();
t_826 = __nm_seq(&*{t_824}, &*{t_825});
if (t_826) != 0 {
t_827 = Big::S(9i64);
t_828 = Big::S(36i64);
t_829 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_827.clone(), Big::S(0i64))) | (((__nm_blt(t_828.clone(), Big::S(0i64))) | (((__nm_blt(t_829.clone(), t_827.clone())) | (__nm_blt(__nm_bsub(t_829.clone(), t_827.clone()), t_828.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_830 = (((__nm_btos(t_827.clone())) as u64)).wrapping_add(((__nm_btos(t_828.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_827.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_830)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_831 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_827)) as u64), ((__nm_btos(t_828)) as u64));
t_832 = Big::S(8i64);
t_833 = __nm_bofu(((__nm_sblen(&*{t_831.clone()})) as u128));
if (((__nm_blt(t_832.clone(), Big::S(0i64))) | (__nm_ble(t_833, t_832.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_834 = __nm_sbat(&*{t_831}, ((__nm_btos(t_832)) as u64));
t_835 = __nm_bofu(((t_834) as u128));
t_836 = Big::S(45i64);
t_837 = __nm_beq(t_835, t_836);
t_838 = Big::S(9i64);
t_839 = Big::S(36i64);
t_840 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_838.clone(), Big::S(0i64))) | (((__nm_blt(t_839.clone(), Big::S(0i64))) | (((__nm_blt(t_840.clone(), t_838.clone())) | (__nm_blt(__nm_bsub(t_840.clone(), t_838.clone()), t_839.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_841 = (((__nm_btos(t_838.clone())) as u64)).wrapping_add(((__nm_btos(t_839.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_838.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_841)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_842 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_838)) as u64), ((__nm_btos(t_839)) as u64));
t_843 = Big::S(13i64);
t_844 = __nm_bofu(((__nm_sblen(&*{t_842.clone()})) as u128));
if (((__nm_blt(t_843.clone(), Big::S(0i64))) | (__nm_ble(t_844, t_843.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_845 = __nm_sbat(&*{t_842}, ((__nm_btos(t_843)) as u64));
t_846 = __nm_bofu(((t_845) as u128));
t_847 = Big::S(45i64);
t_848 = __nm_beq(t_846, t_847);
t_849 = ((t_837) & (t_848));
t_850 = Big::S(9i64);
t_851 = Big::S(36i64);
t_852 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_850.clone(), Big::S(0i64))) | (((__nm_blt(t_851.clone(), Big::S(0i64))) | (((__nm_blt(t_852.clone(), t_850.clone())) | (__nm_blt(__nm_bsub(t_852.clone(), t_850.clone()), t_851.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_853 = (((__nm_btos(t_850.clone())) as u64)).wrapping_add(((__nm_btos(t_851.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_850.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_853)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_854 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_850)) as u64), ((__nm_btos(t_851)) as u64));
t_855 = Big::S(18i64);
t_856 = __nm_bofu(((__nm_sblen(&*{t_854.clone()})) as u128));
if (((__nm_blt(t_855.clone(), Big::S(0i64))) | (__nm_ble(t_856, t_855.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_857 = __nm_sbat(&*{t_854}, ((__nm_btos(t_855)) as u64));
t_858 = __nm_bofu(((t_857) as u128));
t_859 = Big::S(45i64);
t_860 = __nm_beq(t_858, t_859);
t_861 = ((t_849) & (t_860));
t_862 = Big::S(9i64);
t_863 = Big::S(36i64);
t_864 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_862.clone(), Big::S(0i64))) | (((__nm_blt(t_863.clone(), Big::S(0i64))) | (((__nm_blt(t_864.clone(), t_862.clone())) | (__nm_blt(__nm_bsub(t_864.clone(), t_862.clone()), t_863.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_865 = (((__nm_btos(t_862.clone())) as u64)).wrapping_add(((__nm_btos(t_863.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_862.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_865)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_866 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_862)) as u64), ((__nm_btos(t_863)) as u64));
t_867 = Big::S(23i64);
t_868 = __nm_bofu(((__nm_sblen(&*{t_866.clone()})) as u128));
if (((__nm_blt(t_867.clone(), Big::S(0i64))) | (__nm_ble(t_868, t_867.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_869 = __nm_sbat(&*{t_866}, ((__nm_btos(t_867)) as u64));
t_870 = __nm_bofu(((t_869) as u128));
t_871 = Big::S(45i64);
t_872 = __nm_beq(t_870, t_871);
t_873 = ((t_861) & (t_872));
if (t_873) != 0 {
t_897 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_874(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_898 = Big::S(9i64);
t_899 = Big::S(36i64);
t_900 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_898.clone(), Big::S(0i64))) | (((__nm_blt(t_899.clone(), Big::S(0i64))) | (((__nm_blt(t_900.clone(), t_898.clone())) | (__nm_blt(__nm_bsub(t_900.clone(), t_898.clone()), t_899.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_901 = (((__nm_btos(t_898.clone())) as u64)).wrapping_add(((__nm_btos(t_899.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_898.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_901)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_902 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_898)) as u64), ((__nm_btos(t_899)) as u64));
t_903 = Big::S(0i64);
t_904 = Big::S(8i64);
t_905 = __nm_bofu(((__nm_sblen(&*{t_902.clone()})) as u128));
if (((__nm_blt(t_903.clone(), Big::S(0i64))) | (((__nm_blt(t_904.clone(), Big::S(0i64))) | (((__nm_blt(t_905.clone(), t_903.clone())) | (__nm_blt(__nm_bsub(t_905.clone(), t_903.clone()), t_904.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_906 = (((__nm_btos(t_903.clone())) as u64)).wrapping_add(((__nm_btos(t_904.clone())) as u64));
if ((((((__nm_sbound(&*{t_902.clone()}, ((__nm_btos(t_903.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_902.clone()}, t_906)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_907 = __nm_sslice(&*{t_902}, ((__nm_btos(t_903)) as u64), ((__nm_btos(t_904)) as u64));
t_908 = Big::S(9i64);
t_909 = Big::S(36i64);
t_910 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_908.clone(), Big::S(0i64))) | (((__nm_blt(t_909.clone(), Big::S(0i64))) | (((__nm_blt(t_910.clone(), t_908.clone())) | (__nm_blt(__nm_bsub(t_910.clone(), t_908.clone()), t_909.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_911 = (((__nm_btos(t_908.clone())) as u64)).wrapping_add(((__nm_btos(t_909.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_908.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_911)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_912 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_908)) as u64), ((__nm_btos(t_909)) as u64));
t_913 = Big::S(9i64);
t_914 = Big::S(4i64);
t_915 = __nm_bofu(((__nm_sblen(&*{t_912.clone()})) as u128));
if (((__nm_blt(t_913.clone(), Big::S(0i64))) | (((__nm_blt(t_914.clone(), Big::S(0i64))) | (((__nm_blt(t_915.clone(), t_913.clone())) | (__nm_blt(__nm_bsub(t_915.clone(), t_913.clone()), t_914.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_916 = (((__nm_btos(t_913.clone())) as u64)).wrapping_add(((__nm_btos(t_914.clone())) as u64));
if ((((((__nm_sbound(&*{t_912.clone()}, ((__nm_btos(t_913.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_912.clone()}, t_916)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_917 = __nm_sslice(&*{t_912}, ((__nm_btos(t_913)) as u64), ((__nm_btos(t_914)) as u64));
t_918 = __nm_cat(t_907, &*{t_917});
t_919 = Big::S(9i64);
t_920 = Big::S(36i64);
t_921 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_919.clone(), Big::S(0i64))) | (((__nm_blt(t_920.clone(), Big::S(0i64))) | (((__nm_blt(t_921.clone(), t_919.clone())) | (__nm_blt(__nm_bsub(t_921.clone(), t_919.clone()), t_920.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_922 = (((__nm_btos(t_919.clone())) as u64)).wrapping_add(((__nm_btos(t_920.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_919.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_922)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_923 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_919)) as u64), ((__nm_btos(t_920)) as u64));
t_924 = Big::S(14i64);
t_925 = Big::S(4i64);
t_926 = __nm_bofu(((__nm_sblen(&*{t_923.clone()})) as u128));
if (((__nm_blt(t_924.clone(), Big::S(0i64))) | (((__nm_blt(t_925.clone(), Big::S(0i64))) | (((__nm_blt(t_926.clone(), t_924.clone())) | (__nm_blt(__nm_bsub(t_926.clone(), t_924.clone()), t_925.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_927 = (((__nm_btos(t_924.clone())) as u64)).wrapping_add(((__nm_btos(t_925.clone())) as u64));
if ((((((__nm_sbound(&*{t_923.clone()}, ((__nm_btos(t_924.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_923.clone()}, t_927)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_928 = __nm_sslice(&*{t_923}, ((__nm_btos(t_924)) as u64), ((__nm_btos(t_925)) as u64));
t_929 = __nm_cat(t_918, &*{t_928});
t_930 = Big::S(9i64);
t_931 = Big::S(36i64);
t_932 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_930.clone(), Big::S(0i64))) | (((__nm_blt(t_931.clone(), Big::S(0i64))) | (((__nm_blt(t_932.clone(), t_930.clone())) | (__nm_blt(__nm_bsub(t_932.clone(), t_930.clone()), t_931.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_933 = (((__nm_btos(t_930.clone())) as u64)).wrapping_add(((__nm_btos(t_931.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_930.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_933)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_934 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_930)) as u64), ((__nm_btos(t_931)) as u64));
t_935 = Big::S(19i64);
t_936 = Big::S(4i64);
t_937 = __nm_bofu(((__nm_sblen(&*{t_934.clone()})) as u128));
if (((__nm_blt(t_935.clone(), Big::S(0i64))) | (((__nm_blt(t_936.clone(), Big::S(0i64))) | (((__nm_blt(t_937.clone(), t_935.clone())) | (__nm_blt(__nm_bsub(t_937.clone(), t_935.clone()), t_936.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_938 = (((__nm_btos(t_935.clone())) as u64)).wrapping_add(((__nm_btos(t_936.clone())) as u64));
if ((((((__nm_sbound(&*{t_934.clone()}, ((__nm_btos(t_935.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_934.clone()}, t_938)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_939 = __nm_sslice(&*{t_934}, ((__nm_btos(t_935)) as u64), ((__nm_btos(t_936)) as u64));
t_940 = __nm_cat(t_929, &*{t_939});
t_941 = Big::S(9i64);
t_942 = Big::S(36i64);
t_943 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_941.clone(), Big::S(0i64))) | (((__nm_blt(t_942.clone(), Big::S(0i64))) | (((__nm_blt(t_943.clone(), t_941.clone())) | (__nm_blt(__nm_bsub(t_943.clone(), t_941.clone()), t_942.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_944 = (((__nm_btos(t_941.clone())) as u64)).wrapping_add(((__nm_btos(t_942.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_941.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_944)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_945 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_941)) as u64), ((__nm_btos(t_942)) as u64));
t_946 = Big::S(24i64);
t_947 = Big::S(12i64);
t_948 = __nm_bofu(((__nm_sblen(&*{t_945.clone()})) as u128));
if (((__nm_blt(t_946.clone(), Big::S(0i64))) | (((__nm_blt(t_947.clone(), Big::S(0i64))) | (((__nm_blt(t_948.clone(), t_946.clone())) | (__nm_blt(__nm_bsub(t_948.clone(), t_946.clone()), t_947.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_949 = (((__nm_btos(t_946.clone())) as u64)).wrapping_add(((__nm_btos(t_947.clone())) as u64));
if ((((((__nm_sbound(&*{t_945.clone()}, ((__nm_btos(t_946.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_945.clone()}, t_949)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_950 = __nm_sslice(&*{t_945}, ((__nm_btos(t_946)) as u64), ((__nm_btos(t_947)) as u64));
t_951 = __nm_cat(t_940, &*{t_950});
t_952 = k_std_str_bytes_33c0a508(t_951);
t_953 = k_std_array_all_2c953a97_u(t_897, t_952);
if (t_953) != 0 {
t_954 = Big::S(9i64);
t_955 = Big::S(36i64);
t_956 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_954.clone(), Big::S(0i64))) | (((__nm_blt(t_955.clone(), Big::S(0i64))) | (((__nm_blt(t_956.clone(), t_954.clone())) | (__nm_blt(__nm_bsub(t_956.clone(), t_954.clone()), t_955.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_957 = (((__nm_btos(t_954.clone())) as u64)).wrapping_add(((__nm_btos(t_955.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_954.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_957)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_958 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_954)) as u64), ((__nm_btos(t_955)) as u64));
t_959 = Big::S(0i64);
t_960 = Big::S(8i64);
t_961 = __nm_bofu(((__nm_sblen(&*{t_958.clone()})) as u128));
if (((__nm_blt(t_959.clone(), Big::S(0i64))) | (((__nm_blt(t_960.clone(), Big::S(0i64))) | (((__nm_blt(t_961.clone(), t_959.clone())) | (__nm_blt(__nm_bsub(t_961.clone(), t_959.clone()), t_960.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_962 = (((__nm_btos(t_959.clone())) as u64)).wrapping_add(((__nm_btos(t_960.clone())) as u64));
if ((((((__nm_sbound(&*{t_958.clone()}, ((__nm_btos(t_959.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_958.clone()}, t_962)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_963 = __nm_sslice(&*{t_958}, ((__nm_btos(t_959)) as u64), ((__nm_btos(t_960)) as u64));
t_964 = Big::S(9i64);
t_965 = Big::S(36i64);
t_966 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_964.clone(), Big::S(0i64))) | (((__nm_blt(t_965.clone(), Big::S(0i64))) | (((__nm_blt(t_966.clone(), t_964.clone())) | (__nm_blt(__nm_bsub(t_966.clone(), t_964.clone()), t_965.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_967 = (((__nm_btos(t_964.clone())) as u64)).wrapping_add(((__nm_btos(t_965.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_964.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_967)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_968 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_964)) as u64), ((__nm_btos(t_965)) as u64));
t_969 = Big::S(9i64);
t_970 = Big::S(4i64);
t_971 = __nm_bofu(((__nm_sblen(&*{t_968.clone()})) as u128));
if (((__nm_blt(t_969.clone(), Big::S(0i64))) | (((__nm_blt(t_970.clone(), Big::S(0i64))) | (((__nm_blt(t_971.clone(), t_969.clone())) | (__nm_blt(__nm_bsub(t_971.clone(), t_969.clone()), t_970.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_972 = (((__nm_btos(t_969.clone())) as u64)).wrapping_add(((__nm_btos(t_970.clone())) as u64));
if ((((((__nm_sbound(&*{t_968.clone()}, ((__nm_btos(t_969.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_968.clone()}, t_972)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_973 = __nm_sslice(&*{t_968}, ((__nm_btos(t_969)) as u64), ((__nm_btos(t_970)) as u64));
t_974 = __nm_cat(t_963, &*{t_973});
t_975 = Big::S(9i64);
t_976 = Big::S(36i64);
t_977 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_975.clone(), Big::S(0i64))) | (((__nm_blt(t_976.clone(), Big::S(0i64))) | (((__nm_blt(t_977.clone(), t_975.clone())) | (__nm_blt(__nm_bsub(t_977.clone(), t_975.clone()), t_976.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_978 = (((__nm_btos(t_975.clone())) as u64)).wrapping_add(((__nm_btos(t_976.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_975.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_978)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_979 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_975)) as u64), ((__nm_btos(t_976)) as u64));
t_980 = Big::S(14i64);
t_981 = Big::S(4i64);
t_982 = __nm_bofu(((__nm_sblen(&*{t_979.clone()})) as u128));
if (((__nm_blt(t_980.clone(), Big::S(0i64))) | (((__nm_blt(t_981.clone(), Big::S(0i64))) | (((__nm_blt(t_982.clone(), t_980.clone())) | (__nm_blt(__nm_bsub(t_982.clone(), t_980.clone()), t_981.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_983 = (((__nm_btos(t_980.clone())) as u64)).wrapping_add(((__nm_btos(t_981.clone())) as u64));
if ((((((__nm_sbound(&*{t_979.clone()}, ((__nm_btos(t_980.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_979.clone()}, t_983)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_984 = __nm_sslice(&*{t_979}, ((__nm_btos(t_980)) as u64), ((__nm_btos(t_981)) as u64));
t_985 = __nm_cat(t_974, &*{t_984});
t_986 = Big::S(9i64);
t_987 = Big::S(36i64);
t_988 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_986.clone(), Big::S(0i64))) | (((__nm_blt(t_987.clone(), Big::S(0i64))) | (((__nm_blt(t_988.clone(), t_986.clone())) | (__nm_blt(__nm_bsub(t_988.clone(), t_986.clone()), t_987.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_989 = (((__nm_btos(t_986.clone())) as u64)).wrapping_add(((__nm_btos(t_987.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_986.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_989)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_990 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_986)) as u64), ((__nm_btos(t_987)) as u64));
t_991 = Big::S(19i64);
t_992 = Big::S(4i64);
t_993 = __nm_bofu(((__nm_sblen(&*{t_990.clone()})) as u128));
if (((__nm_blt(t_991.clone(), Big::S(0i64))) | (((__nm_blt(t_992.clone(), Big::S(0i64))) | (((__nm_blt(t_993.clone(), t_991.clone())) | (__nm_blt(__nm_bsub(t_993.clone(), t_991.clone()), t_992.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_994 = (((__nm_btos(t_991.clone())) as u64)).wrapping_add(((__nm_btos(t_992.clone())) as u64));
if ((((((__nm_sbound(&*{t_990.clone()}, ((__nm_btos(t_991.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_990.clone()}, t_994)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_995 = __nm_sslice(&*{t_990}, ((__nm_btos(t_991)) as u64), ((__nm_btos(t_992)) as u64));
t_996 = __nm_cat(t_985, &*{t_995});
t_997 = Big::S(9i64);
t_998 = Big::S(36i64);
t_999 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_997.clone(), Big::S(0i64))) | (((__nm_blt(t_998.clone(), Big::S(0i64))) | (((__nm_blt(t_999.clone(), t_997.clone())) | (__nm_blt(__nm_bsub(t_999.clone(), t_997.clone()), t_998.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1000 = (((__nm_btos(t_997.clone())) as u64)).wrapping_add(((__nm_btos(t_998.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_997.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1000)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1001 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_997)) as u64), ((__nm_btos(t_998)) as u64));
t_1002 = Big::S(24i64);
t_1003 = Big::S(12i64);
t_1004 = __nm_bofu(((__nm_sblen(&*{t_1001.clone()})) as u128));
if (((__nm_blt(t_1002.clone(), Big::S(0i64))) | (((__nm_blt(t_1003.clone(), Big::S(0i64))) | (((__nm_blt(t_1004.clone(), t_1002.clone())) | (__nm_blt(__nm_bsub(t_1004.clone(), t_1002.clone()), t_1003.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1005 = (((__nm_btos(t_1002.clone())) as u64)).wrapping_add(((__nm_btos(t_1003.clone())) as u64));
if ((((((__nm_sbound(&*{t_1001.clone()}, ((__nm_btos(t_1002.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1001.clone()}, t_1005)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1006 = __nm_sslice(&*{t_1001}, ((__nm_btos(t_1002)) as u64), ((__nm_btos(t_1003)) as u64));
t_1007 = __nm_cat(t_996, &*{t_1006});
t_1008 = k_std_str_lower_ascii_e68674d5(t_1007);
t_1009 = Big::S(0i64);
t_1010 = Big::S(8i64);
t_1011 = __nm_bofu(((__nm_sblen(&*{t_1008.clone()})) as u128));
if (((__nm_blt(t_1009.clone(), Big::S(0i64))) | (((__nm_blt(t_1010.clone(), Big::S(0i64))) | (((__nm_blt(t_1011.clone(), t_1009.clone())) | (__nm_blt(__nm_bsub(t_1011.clone(), t_1009.clone()), t_1010.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1012 = (((__nm_btos(t_1009.clone())) as u64)).wrapping_add(((__nm_btos(t_1010.clone())) as u64));
if ((((((__nm_sbound(&*{t_1008.clone()}, ((__nm_btos(t_1009.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1008.clone()}, t_1012)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1013 = __nm_sslice(&*{t_1008}, ((__nm_btos(t_1009)) as u64), ((__nm_btos(t_1010)) as u64));
t_1014 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_1015 = __nm_cat(t_1013, &*{t_1014});
t_1016 = Big::S(9i64);
t_1017 = Big::S(36i64);
t_1018 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1016.clone(), Big::S(0i64))) | (((__nm_blt(t_1017.clone(), Big::S(0i64))) | (((__nm_blt(t_1018.clone(), t_1016.clone())) | (__nm_blt(__nm_bsub(t_1018.clone(), t_1016.clone()), t_1017.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1019 = (((__nm_btos(t_1016.clone())) as u64)).wrapping_add(((__nm_btos(t_1017.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1016.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1019)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1020 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1016)) as u64), ((__nm_btos(t_1017)) as u64));
t_1021 = Big::S(0i64);
t_1022 = Big::S(8i64);
t_1023 = __nm_bofu(((__nm_sblen(&*{t_1020.clone()})) as u128));
if (((__nm_blt(t_1021.clone(), Big::S(0i64))) | (((__nm_blt(t_1022.clone(), Big::S(0i64))) | (((__nm_blt(t_1023.clone(), t_1021.clone())) | (__nm_blt(__nm_bsub(t_1023.clone(), t_1021.clone()), t_1022.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1024 = (((__nm_btos(t_1021.clone())) as u64)).wrapping_add(((__nm_btos(t_1022.clone())) as u64));
if ((((((__nm_sbound(&*{t_1020.clone()}, ((__nm_btos(t_1021.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1020.clone()}, t_1024)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1025 = __nm_sslice(&*{t_1020}, ((__nm_btos(t_1021)) as u64), ((__nm_btos(t_1022)) as u64));
t_1026 = Big::S(9i64);
t_1027 = Big::S(36i64);
t_1028 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1026.clone(), Big::S(0i64))) | (((__nm_blt(t_1027.clone(), Big::S(0i64))) | (((__nm_blt(t_1028.clone(), t_1026.clone())) | (__nm_blt(__nm_bsub(t_1028.clone(), t_1026.clone()), t_1027.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1029 = (((__nm_btos(t_1026.clone())) as u64)).wrapping_add(((__nm_btos(t_1027.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1026.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1029)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1030 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1026)) as u64), ((__nm_btos(t_1027)) as u64));
t_1031 = Big::S(9i64);
t_1032 = Big::S(4i64);
t_1033 = __nm_bofu(((__nm_sblen(&*{t_1030.clone()})) as u128));
if (((__nm_blt(t_1031.clone(), Big::S(0i64))) | (((__nm_blt(t_1032.clone(), Big::S(0i64))) | (((__nm_blt(t_1033.clone(), t_1031.clone())) | (__nm_blt(__nm_bsub(t_1033.clone(), t_1031.clone()), t_1032.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1034 = (((__nm_btos(t_1031.clone())) as u64)).wrapping_add(((__nm_btos(t_1032.clone())) as u64));
if ((((((__nm_sbound(&*{t_1030.clone()}, ((__nm_btos(t_1031.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1030.clone()}, t_1034)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1035 = __nm_sslice(&*{t_1030}, ((__nm_btos(t_1031)) as u64), ((__nm_btos(t_1032)) as u64));
t_1036 = __nm_cat(t_1025, &*{t_1035});
t_1037 = Big::S(9i64);
t_1038 = Big::S(36i64);
t_1039 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1037.clone(), Big::S(0i64))) | (((__nm_blt(t_1038.clone(), Big::S(0i64))) | (((__nm_blt(t_1039.clone(), t_1037.clone())) | (__nm_blt(__nm_bsub(t_1039.clone(), t_1037.clone()), t_1038.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1040 = (((__nm_btos(t_1037.clone())) as u64)).wrapping_add(((__nm_btos(t_1038.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1037.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1040)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1041 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1037)) as u64), ((__nm_btos(t_1038)) as u64));
t_1042 = Big::S(14i64);
t_1043 = Big::S(4i64);
t_1044 = __nm_bofu(((__nm_sblen(&*{t_1041.clone()})) as u128));
if (((__nm_blt(t_1042.clone(), Big::S(0i64))) | (((__nm_blt(t_1043.clone(), Big::S(0i64))) | (((__nm_blt(t_1044.clone(), t_1042.clone())) | (__nm_blt(__nm_bsub(t_1044.clone(), t_1042.clone()), t_1043.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1045 = (((__nm_btos(t_1042.clone())) as u64)).wrapping_add(((__nm_btos(t_1043.clone())) as u64));
if ((((((__nm_sbound(&*{t_1041.clone()}, ((__nm_btos(t_1042.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1041.clone()}, t_1045)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1046 = __nm_sslice(&*{t_1041}, ((__nm_btos(t_1042)) as u64), ((__nm_btos(t_1043)) as u64));
t_1047 = __nm_cat(t_1036, &*{t_1046});
t_1048 = Big::S(9i64);
t_1049 = Big::S(36i64);
t_1050 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1048.clone(), Big::S(0i64))) | (((__nm_blt(t_1049.clone(), Big::S(0i64))) | (((__nm_blt(t_1050.clone(), t_1048.clone())) | (__nm_blt(__nm_bsub(t_1050.clone(), t_1048.clone()), t_1049.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1051 = (((__nm_btos(t_1048.clone())) as u64)).wrapping_add(((__nm_btos(t_1049.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1048.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1051)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1052 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1048)) as u64), ((__nm_btos(t_1049)) as u64));
t_1053 = Big::S(19i64);
t_1054 = Big::S(4i64);
t_1055 = __nm_bofu(((__nm_sblen(&*{t_1052.clone()})) as u128));
if (((__nm_blt(t_1053.clone(), Big::S(0i64))) | (((__nm_blt(t_1054.clone(), Big::S(0i64))) | (((__nm_blt(t_1055.clone(), t_1053.clone())) | (__nm_blt(__nm_bsub(t_1055.clone(), t_1053.clone()), t_1054.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1056 = (((__nm_btos(t_1053.clone())) as u64)).wrapping_add(((__nm_btos(t_1054.clone())) as u64));
if ((((((__nm_sbound(&*{t_1052.clone()}, ((__nm_btos(t_1053.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1052.clone()}, t_1056)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1057 = __nm_sslice(&*{t_1052}, ((__nm_btos(t_1053)) as u64), ((__nm_btos(t_1054)) as u64));
t_1058 = __nm_cat(t_1047, &*{t_1057});
t_1059 = Big::S(9i64);
t_1060 = Big::S(36i64);
t_1061 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1059.clone(), Big::S(0i64))) | (((__nm_blt(t_1060.clone(), Big::S(0i64))) | (((__nm_blt(t_1061.clone(), t_1059.clone())) | (__nm_blt(__nm_bsub(t_1061.clone(), t_1059.clone()), t_1060.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1062 = (((__nm_btos(t_1059.clone())) as u64)).wrapping_add(((__nm_btos(t_1060.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1059.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1062)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1063 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1059)) as u64), ((__nm_btos(t_1060)) as u64));
t_1064 = Big::S(24i64);
t_1065 = Big::S(12i64);
t_1066 = __nm_bofu(((__nm_sblen(&*{t_1063.clone()})) as u128));
if (((__nm_blt(t_1064.clone(), Big::S(0i64))) | (((__nm_blt(t_1065.clone(), Big::S(0i64))) | (((__nm_blt(t_1066.clone(), t_1064.clone())) | (__nm_blt(__nm_bsub(t_1066.clone(), t_1064.clone()), t_1065.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1067 = (((__nm_btos(t_1064.clone())) as u64)).wrapping_add(((__nm_btos(t_1065.clone())) as u64));
if ((((((__nm_sbound(&*{t_1063.clone()}, ((__nm_btos(t_1064.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1063.clone()}, t_1067)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1068 = __nm_sslice(&*{t_1063}, ((__nm_btos(t_1064)) as u64), ((__nm_btos(t_1065)) as u64));
t_1069 = __nm_cat(t_1058, &*{t_1068});
t_1070 = k_std_str_lower_ascii_e68674d5(t_1069);
t_1071 = Big::S(8i64);
t_1072 = Big::S(4i64);
t_1073 = __nm_bofu(((__nm_sblen(&*{t_1070.clone()})) as u128));
if (((__nm_blt(t_1071.clone(), Big::S(0i64))) | (((__nm_blt(t_1072.clone(), Big::S(0i64))) | (((__nm_blt(t_1073.clone(), t_1071.clone())) | (__nm_blt(__nm_bsub(t_1073.clone(), t_1071.clone()), t_1072.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1074 = (((__nm_btos(t_1071.clone())) as u64)).wrapping_add(((__nm_btos(t_1072.clone())) as u64));
if ((((((__nm_sbound(&*{t_1070.clone()}, ((__nm_btos(t_1071.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1070.clone()}, t_1074)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1075 = __nm_sslice(&*{t_1070}, ((__nm_btos(t_1071)) as u64), ((__nm_btos(t_1072)) as u64));
t_1076 = __nm_cat(t_1015, &*{t_1075});
t_1077 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_1078 = __nm_cat(t_1076, &*{t_1077});
t_1079 = Big::S(9i64);
t_1080 = Big::S(36i64);
t_1081 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1079.clone(), Big::S(0i64))) | (((__nm_blt(t_1080.clone(), Big::S(0i64))) | (((__nm_blt(t_1081.clone(), t_1079.clone())) | (__nm_blt(__nm_bsub(t_1081.clone(), t_1079.clone()), t_1080.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1082 = (((__nm_btos(t_1079.clone())) as u64)).wrapping_add(((__nm_btos(t_1080.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1079.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1082)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1083 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1079)) as u64), ((__nm_btos(t_1080)) as u64));
t_1084 = Big::S(0i64);
t_1085 = Big::S(8i64);
t_1086 = __nm_bofu(((__nm_sblen(&*{t_1083.clone()})) as u128));
if (((__nm_blt(t_1084.clone(), Big::S(0i64))) | (((__nm_blt(t_1085.clone(), Big::S(0i64))) | (((__nm_blt(t_1086.clone(), t_1084.clone())) | (__nm_blt(__nm_bsub(t_1086.clone(), t_1084.clone()), t_1085.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1087 = (((__nm_btos(t_1084.clone())) as u64)).wrapping_add(((__nm_btos(t_1085.clone())) as u64));
if ((((((__nm_sbound(&*{t_1083.clone()}, ((__nm_btos(t_1084.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1083.clone()}, t_1087)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1088 = __nm_sslice(&*{t_1083}, ((__nm_btos(t_1084)) as u64), ((__nm_btos(t_1085)) as u64));
t_1089 = Big::S(9i64);
t_1090 = Big::S(36i64);
t_1091 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1089.clone(), Big::S(0i64))) | (((__nm_blt(t_1090.clone(), Big::S(0i64))) | (((__nm_blt(t_1091.clone(), t_1089.clone())) | (__nm_blt(__nm_bsub(t_1091.clone(), t_1089.clone()), t_1090.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1092 = (((__nm_btos(t_1089.clone())) as u64)).wrapping_add(((__nm_btos(t_1090.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1089.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1092)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1093 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1089)) as u64), ((__nm_btos(t_1090)) as u64));
t_1094 = Big::S(9i64);
t_1095 = Big::S(4i64);
t_1096 = __nm_bofu(((__nm_sblen(&*{t_1093.clone()})) as u128));
if (((__nm_blt(t_1094.clone(), Big::S(0i64))) | (((__nm_blt(t_1095.clone(), Big::S(0i64))) | (((__nm_blt(t_1096.clone(), t_1094.clone())) | (__nm_blt(__nm_bsub(t_1096.clone(), t_1094.clone()), t_1095.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1097 = (((__nm_btos(t_1094.clone())) as u64)).wrapping_add(((__nm_btos(t_1095.clone())) as u64));
if ((((((__nm_sbound(&*{t_1093.clone()}, ((__nm_btos(t_1094.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1093.clone()}, t_1097)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1098 = __nm_sslice(&*{t_1093}, ((__nm_btos(t_1094)) as u64), ((__nm_btos(t_1095)) as u64));
t_1099 = __nm_cat(t_1088, &*{t_1098});
t_1100 = Big::S(9i64);
t_1101 = Big::S(36i64);
t_1102 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1100.clone(), Big::S(0i64))) | (((__nm_blt(t_1101.clone(), Big::S(0i64))) | (((__nm_blt(t_1102.clone(), t_1100.clone())) | (__nm_blt(__nm_bsub(t_1102.clone(), t_1100.clone()), t_1101.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1103 = (((__nm_btos(t_1100.clone())) as u64)).wrapping_add(((__nm_btos(t_1101.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1100.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1103)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1104 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1100)) as u64), ((__nm_btos(t_1101)) as u64));
t_1105 = Big::S(14i64);
t_1106 = Big::S(4i64);
t_1107 = __nm_bofu(((__nm_sblen(&*{t_1104.clone()})) as u128));
if (((__nm_blt(t_1105.clone(), Big::S(0i64))) | (((__nm_blt(t_1106.clone(), Big::S(0i64))) | (((__nm_blt(t_1107.clone(), t_1105.clone())) | (__nm_blt(__nm_bsub(t_1107.clone(), t_1105.clone()), t_1106.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1108 = (((__nm_btos(t_1105.clone())) as u64)).wrapping_add(((__nm_btos(t_1106.clone())) as u64));
if ((((((__nm_sbound(&*{t_1104.clone()}, ((__nm_btos(t_1105.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1104.clone()}, t_1108)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1109 = __nm_sslice(&*{t_1104}, ((__nm_btos(t_1105)) as u64), ((__nm_btos(t_1106)) as u64));
t_1110 = __nm_cat(t_1099, &*{t_1109});
t_1111 = Big::S(9i64);
t_1112 = Big::S(36i64);
t_1113 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1111.clone(), Big::S(0i64))) | (((__nm_blt(t_1112.clone(), Big::S(0i64))) | (((__nm_blt(t_1113.clone(), t_1111.clone())) | (__nm_blt(__nm_bsub(t_1113.clone(), t_1111.clone()), t_1112.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1114 = (((__nm_btos(t_1111.clone())) as u64)).wrapping_add(((__nm_btos(t_1112.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1111.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1114)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1115 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1111)) as u64), ((__nm_btos(t_1112)) as u64));
t_1116 = Big::S(19i64);
t_1117 = Big::S(4i64);
t_1118 = __nm_bofu(((__nm_sblen(&*{t_1115.clone()})) as u128));
if (((__nm_blt(t_1116.clone(), Big::S(0i64))) | (((__nm_blt(t_1117.clone(), Big::S(0i64))) | (((__nm_blt(t_1118.clone(), t_1116.clone())) | (__nm_blt(__nm_bsub(t_1118.clone(), t_1116.clone()), t_1117.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1119 = (((__nm_btos(t_1116.clone())) as u64)).wrapping_add(((__nm_btos(t_1117.clone())) as u64));
if ((((((__nm_sbound(&*{t_1115.clone()}, ((__nm_btos(t_1116.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1115.clone()}, t_1119)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1120 = __nm_sslice(&*{t_1115}, ((__nm_btos(t_1116)) as u64), ((__nm_btos(t_1117)) as u64));
t_1121 = __nm_cat(t_1110, &*{t_1120});
t_1122 = Big::S(9i64);
t_1123 = Big::S(36i64);
t_1124 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1122.clone(), Big::S(0i64))) | (((__nm_blt(t_1123.clone(), Big::S(0i64))) | (((__nm_blt(t_1124.clone(), t_1122.clone())) | (__nm_blt(__nm_bsub(t_1124.clone(), t_1122.clone()), t_1123.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1125 = (((__nm_btos(t_1122.clone())) as u64)).wrapping_add(((__nm_btos(t_1123.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1122.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1125)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1126 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1122)) as u64), ((__nm_btos(t_1123)) as u64));
t_1127 = Big::S(24i64);
t_1128 = Big::S(12i64);
t_1129 = __nm_bofu(((__nm_sblen(&*{t_1126.clone()})) as u128));
if (((__nm_blt(t_1127.clone(), Big::S(0i64))) | (((__nm_blt(t_1128.clone(), Big::S(0i64))) | (((__nm_blt(t_1129.clone(), t_1127.clone())) | (__nm_blt(__nm_bsub(t_1129.clone(), t_1127.clone()), t_1128.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1130 = (((__nm_btos(t_1127.clone())) as u64)).wrapping_add(((__nm_btos(t_1128.clone())) as u64));
if ((((((__nm_sbound(&*{t_1126.clone()}, ((__nm_btos(t_1127.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1126.clone()}, t_1130)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1131 = __nm_sslice(&*{t_1126}, ((__nm_btos(t_1127)) as u64), ((__nm_btos(t_1128)) as u64));
t_1132 = __nm_cat(t_1121, &*{t_1131});
t_1133 = k_std_str_lower_ascii_e68674d5(t_1132);
t_1134 = Big::S(12i64);
t_1135 = Big::S(4i64);
t_1136 = __nm_bofu(((__nm_sblen(&*{t_1133.clone()})) as u128));
if (((__nm_blt(t_1134.clone(), Big::S(0i64))) | (((__nm_blt(t_1135.clone(), Big::S(0i64))) | (((__nm_blt(t_1136.clone(), t_1134.clone())) | (__nm_blt(__nm_bsub(t_1136.clone(), t_1134.clone()), t_1135.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1137 = (((__nm_btos(t_1134.clone())) as u64)).wrapping_add(((__nm_btos(t_1135.clone())) as u64));
if ((((((__nm_sbound(&*{t_1133.clone()}, ((__nm_btos(t_1134.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1133.clone()}, t_1137)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1138 = __nm_sslice(&*{t_1133}, ((__nm_btos(t_1134)) as u64), ((__nm_btos(t_1135)) as u64));
t_1139 = __nm_cat(t_1078, &*{t_1138});
t_1140 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_1141 = __nm_cat(t_1139, &*{t_1140});
t_1142 = Big::S(9i64);
t_1143 = Big::S(36i64);
t_1144 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1142.clone(), Big::S(0i64))) | (((__nm_blt(t_1143.clone(), Big::S(0i64))) | (((__nm_blt(t_1144.clone(), t_1142.clone())) | (__nm_blt(__nm_bsub(t_1144.clone(), t_1142.clone()), t_1143.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1145 = (((__nm_btos(t_1142.clone())) as u64)).wrapping_add(((__nm_btos(t_1143.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1142.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1145)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1146 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1142)) as u64), ((__nm_btos(t_1143)) as u64));
t_1147 = Big::S(0i64);
t_1148 = Big::S(8i64);
t_1149 = __nm_bofu(((__nm_sblen(&*{t_1146.clone()})) as u128));
if (((__nm_blt(t_1147.clone(), Big::S(0i64))) | (((__nm_blt(t_1148.clone(), Big::S(0i64))) | (((__nm_blt(t_1149.clone(), t_1147.clone())) | (__nm_blt(__nm_bsub(t_1149.clone(), t_1147.clone()), t_1148.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1150 = (((__nm_btos(t_1147.clone())) as u64)).wrapping_add(((__nm_btos(t_1148.clone())) as u64));
if ((((((__nm_sbound(&*{t_1146.clone()}, ((__nm_btos(t_1147.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1146.clone()}, t_1150)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1151 = __nm_sslice(&*{t_1146}, ((__nm_btos(t_1147)) as u64), ((__nm_btos(t_1148)) as u64));
t_1152 = Big::S(9i64);
t_1153 = Big::S(36i64);
t_1154 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1152.clone(), Big::S(0i64))) | (((__nm_blt(t_1153.clone(), Big::S(0i64))) | (((__nm_blt(t_1154.clone(), t_1152.clone())) | (__nm_blt(__nm_bsub(t_1154.clone(), t_1152.clone()), t_1153.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1155 = (((__nm_btos(t_1152.clone())) as u64)).wrapping_add(((__nm_btos(t_1153.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1152.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1155)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1156 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1152)) as u64), ((__nm_btos(t_1153)) as u64));
t_1157 = Big::S(9i64);
t_1158 = Big::S(4i64);
t_1159 = __nm_bofu(((__nm_sblen(&*{t_1156.clone()})) as u128));
if (((__nm_blt(t_1157.clone(), Big::S(0i64))) | (((__nm_blt(t_1158.clone(), Big::S(0i64))) | (((__nm_blt(t_1159.clone(), t_1157.clone())) | (__nm_blt(__nm_bsub(t_1159.clone(), t_1157.clone()), t_1158.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1160 = (((__nm_btos(t_1157.clone())) as u64)).wrapping_add(((__nm_btos(t_1158.clone())) as u64));
if ((((((__nm_sbound(&*{t_1156.clone()}, ((__nm_btos(t_1157.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1156.clone()}, t_1160)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1161 = __nm_sslice(&*{t_1156}, ((__nm_btos(t_1157)) as u64), ((__nm_btos(t_1158)) as u64));
t_1162 = __nm_cat(t_1151, &*{t_1161});
t_1163 = Big::S(9i64);
t_1164 = Big::S(36i64);
t_1165 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1163.clone(), Big::S(0i64))) | (((__nm_blt(t_1164.clone(), Big::S(0i64))) | (((__nm_blt(t_1165.clone(), t_1163.clone())) | (__nm_blt(__nm_bsub(t_1165.clone(), t_1163.clone()), t_1164.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1166 = (((__nm_btos(t_1163.clone())) as u64)).wrapping_add(((__nm_btos(t_1164.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1163.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1166)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1167 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1163)) as u64), ((__nm_btos(t_1164)) as u64));
t_1168 = Big::S(14i64);
t_1169 = Big::S(4i64);
t_1170 = __nm_bofu(((__nm_sblen(&*{t_1167.clone()})) as u128));
if (((__nm_blt(t_1168.clone(), Big::S(0i64))) | (((__nm_blt(t_1169.clone(), Big::S(0i64))) | (((__nm_blt(t_1170.clone(), t_1168.clone())) | (__nm_blt(__nm_bsub(t_1170.clone(), t_1168.clone()), t_1169.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1171 = (((__nm_btos(t_1168.clone())) as u64)).wrapping_add(((__nm_btos(t_1169.clone())) as u64));
if ((((((__nm_sbound(&*{t_1167.clone()}, ((__nm_btos(t_1168.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1167.clone()}, t_1171)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1172 = __nm_sslice(&*{t_1167}, ((__nm_btos(t_1168)) as u64), ((__nm_btos(t_1169)) as u64));
t_1173 = __nm_cat(t_1162, &*{t_1172});
t_1174 = Big::S(9i64);
t_1175 = Big::S(36i64);
t_1176 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1174.clone(), Big::S(0i64))) | (((__nm_blt(t_1175.clone(), Big::S(0i64))) | (((__nm_blt(t_1176.clone(), t_1174.clone())) | (__nm_blt(__nm_bsub(t_1176.clone(), t_1174.clone()), t_1175.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1177 = (((__nm_btos(t_1174.clone())) as u64)).wrapping_add(((__nm_btos(t_1175.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1174.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1177)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1178 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1174)) as u64), ((__nm_btos(t_1175)) as u64));
t_1179 = Big::S(19i64);
t_1180 = Big::S(4i64);
t_1181 = __nm_bofu(((__nm_sblen(&*{t_1178.clone()})) as u128));
if (((__nm_blt(t_1179.clone(), Big::S(0i64))) | (((__nm_blt(t_1180.clone(), Big::S(0i64))) | (((__nm_blt(t_1181.clone(), t_1179.clone())) | (__nm_blt(__nm_bsub(t_1181.clone(), t_1179.clone()), t_1180.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1182 = (((__nm_btos(t_1179.clone())) as u64)).wrapping_add(((__nm_btos(t_1180.clone())) as u64));
if ((((((__nm_sbound(&*{t_1178.clone()}, ((__nm_btos(t_1179.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1178.clone()}, t_1182)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1183 = __nm_sslice(&*{t_1178}, ((__nm_btos(t_1179)) as u64), ((__nm_btos(t_1180)) as u64));
t_1184 = __nm_cat(t_1173, &*{t_1183});
t_1185 = Big::S(9i64);
t_1186 = Big::S(36i64);
t_1187 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1185.clone(), Big::S(0i64))) | (((__nm_blt(t_1186.clone(), Big::S(0i64))) | (((__nm_blt(t_1187.clone(), t_1185.clone())) | (__nm_blt(__nm_bsub(t_1187.clone(), t_1185.clone()), t_1186.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1188 = (((__nm_btos(t_1185.clone())) as u64)).wrapping_add(((__nm_btos(t_1186.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1185.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1188)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1189 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1185)) as u64), ((__nm_btos(t_1186)) as u64));
t_1190 = Big::S(24i64);
t_1191 = Big::S(12i64);
t_1192 = __nm_bofu(((__nm_sblen(&*{t_1189.clone()})) as u128));
if (((__nm_blt(t_1190.clone(), Big::S(0i64))) | (((__nm_blt(t_1191.clone(), Big::S(0i64))) | (((__nm_blt(t_1192.clone(), t_1190.clone())) | (__nm_blt(__nm_bsub(t_1192.clone(), t_1190.clone()), t_1191.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1193 = (((__nm_btos(t_1190.clone())) as u64)).wrapping_add(((__nm_btos(t_1191.clone())) as u64));
if ((((((__nm_sbound(&*{t_1189.clone()}, ((__nm_btos(t_1190.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1189.clone()}, t_1193)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1194 = __nm_sslice(&*{t_1189}, ((__nm_btos(t_1190)) as u64), ((__nm_btos(t_1191)) as u64));
t_1195 = __nm_cat(t_1184, &*{t_1194});
t_1196 = k_std_str_lower_ascii_e68674d5(t_1195);
t_1197 = Big::S(16i64);
t_1198 = Big::S(4i64);
t_1199 = __nm_bofu(((__nm_sblen(&*{t_1196.clone()})) as u128));
if (((__nm_blt(t_1197.clone(), Big::S(0i64))) | (((__nm_blt(t_1198.clone(), Big::S(0i64))) | (((__nm_blt(t_1199.clone(), t_1197.clone())) | (__nm_blt(__nm_bsub(t_1199.clone(), t_1197.clone()), t_1198.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1200 = (((__nm_btos(t_1197.clone())) as u64)).wrapping_add(((__nm_btos(t_1198.clone())) as u64));
if ((((((__nm_sbound(&*{t_1196.clone()}, ((__nm_btos(t_1197.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1196.clone()}, t_1200)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1201 = __nm_sslice(&*{t_1196}, ((__nm_btos(t_1197)) as u64), ((__nm_btos(t_1198)) as u64));
t_1202 = __nm_cat(t_1141, &*{t_1201});
t_1203 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee();
t_1204 = __nm_cat(t_1202, &*{t_1203});
t_1205 = Big::S(9i64);
t_1206 = Big::S(36i64);
t_1207 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1205.clone(), Big::S(0i64))) | (((__nm_blt(t_1206.clone(), Big::S(0i64))) | (((__nm_blt(t_1207.clone(), t_1205.clone())) | (__nm_blt(__nm_bsub(t_1207.clone(), t_1205.clone()), t_1206.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1208 = (((__nm_btos(t_1205.clone())) as u64)).wrapping_add(((__nm_btos(t_1206.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1205.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1208)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1209 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1205)) as u64), ((__nm_btos(t_1206)) as u64));
t_1210 = Big::S(0i64);
t_1211 = Big::S(8i64);
t_1212 = __nm_bofu(((__nm_sblen(&*{t_1209.clone()})) as u128));
if (((__nm_blt(t_1210.clone(), Big::S(0i64))) | (((__nm_blt(t_1211.clone(), Big::S(0i64))) | (((__nm_blt(t_1212.clone(), t_1210.clone())) | (__nm_blt(__nm_bsub(t_1212.clone(), t_1210.clone()), t_1211.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1213 = (((__nm_btos(t_1210.clone())) as u64)).wrapping_add(((__nm_btos(t_1211.clone())) as u64));
if ((((((__nm_sbound(&*{t_1209.clone()}, ((__nm_btos(t_1210.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1209.clone()}, t_1213)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1214 = __nm_sslice(&*{t_1209}, ((__nm_btos(t_1210)) as u64), ((__nm_btos(t_1211)) as u64));
t_1215 = Big::S(9i64);
t_1216 = Big::S(36i64);
t_1217 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1215.clone(), Big::S(0i64))) | (((__nm_blt(t_1216.clone(), Big::S(0i64))) | (((__nm_blt(t_1217.clone(), t_1215.clone())) | (__nm_blt(__nm_bsub(t_1217.clone(), t_1215.clone()), t_1216.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1218 = (((__nm_btos(t_1215.clone())) as u64)).wrapping_add(((__nm_btos(t_1216.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1215.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1218)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1219 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1215)) as u64), ((__nm_btos(t_1216)) as u64));
t_1220 = Big::S(9i64);
t_1221 = Big::S(4i64);
t_1222 = __nm_bofu(((__nm_sblen(&*{t_1219.clone()})) as u128));
if (((__nm_blt(t_1220.clone(), Big::S(0i64))) | (((__nm_blt(t_1221.clone(), Big::S(0i64))) | (((__nm_blt(t_1222.clone(), t_1220.clone())) | (__nm_blt(__nm_bsub(t_1222.clone(), t_1220.clone()), t_1221.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1223 = (((__nm_btos(t_1220.clone())) as u64)).wrapping_add(((__nm_btos(t_1221.clone())) as u64));
if ((((((__nm_sbound(&*{t_1219.clone()}, ((__nm_btos(t_1220.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1219.clone()}, t_1223)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1224 = __nm_sslice(&*{t_1219}, ((__nm_btos(t_1220)) as u64), ((__nm_btos(t_1221)) as u64));
t_1225 = __nm_cat(t_1214, &*{t_1224});
t_1226 = Big::S(9i64);
t_1227 = Big::S(36i64);
t_1228 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1226.clone(), Big::S(0i64))) | (((__nm_blt(t_1227.clone(), Big::S(0i64))) | (((__nm_blt(t_1228.clone(), t_1226.clone())) | (__nm_blt(__nm_bsub(t_1228.clone(), t_1226.clone()), t_1227.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1229 = (((__nm_btos(t_1226.clone())) as u64)).wrapping_add(((__nm_btos(t_1227.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1226.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1229)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1230 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1226)) as u64), ((__nm_btos(t_1227)) as u64));
t_1231 = Big::S(14i64);
t_1232 = Big::S(4i64);
t_1233 = __nm_bofu(((__nm_sblen(&*{t_1230.clone()})) as u128));
if (((__nm_blt(t_1231.clone(), Big::S(0i64))) | (((__nm_blt(t_1232.clone(), Big::S(0i64))) | (((__nm_blt(t_1233.clone(), t_1231.clone())) | (__nm_blt(__nm_bsub(t_1233.clone(), t_1231.clone()), t_1232.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1234 = (((__nm_btos(t_1231.clone())) as u64)).wrapping_add(((__nm_btos(t_1232.clone())) as u64));
if ((((((__nm_sbound(&*{t_1230.clone()}, ((__nm_btos(t_1231.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1230.clone()}, t_1234)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1235 = __nm_sslice(&*{t_1230}, ((__nm_btos(t_1231)) as u64), ((__nm_btos(t_1232)) as u64));
t_1236 = __nm_cat(t_1225, &*{t_1235});
t_1237 = Big::S(9i64);
t_1238 = Big::S(36i64);
t_1239 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1237.clone(), Big::S(0i64))) | (((__nm_blt(t_1238.clone(), Big::S(0i64))) | (((__nm_blt(t_1239.clone(), t_1237.clone())) | (__nm_blt(__nm_bsub(t_1239.clone(), t_1237.clone()), t_1238.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1240 = (((__nm_btos(t_1237.clone())) as u64)).wrapping_add(((__nm_btos(t_1238.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1237.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1240)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1241 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1237)) as u64), ((__nm_btos(t_1238)) as u64));
t_1242 = Big::S(19i64);
t_1243 = Big::S(4i64);
t_1244 = __nm_bofu(((__nm_sblen(&*{t_1241.clone()})) as u128));
if (((__nm_blt(t_1242.clone(), Big::S(0i64))) | (((__nm_blt(t_1243.clone(), Big::S(0i64))) | (((__nm_blt(t_1244.clone(), t_1242.clone())) | (__nm_blt(__nm_bsub(t_1244.clone(), t_1242.clone()), t_1243.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1245 = (((__nm_btos(t_1242.clone())) as u64)).wrapping_add(((__nm_btos(t_1243.clone())) as u64));
if ((((((__nm_sbound(&*{t_1241.clone()}, ((__nm_btos(t_1242.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1241.clone()}, t_1245)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1246 = __nm_sslice(&*{t_1241}, ((__nm_btos(t_1242)) as u64), ((__nm_btos(t_1243)) as u64));
t_1247 = __nm_cat(t_1236, &*{t_1246});
t_1248 = Big::S(9i64);
t_1249 = Big::S(36i64);
t_1250 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_1248.clone(), Big::S(0i64))) | (((__nm_blt(t_1249.clone(), Big::S(0i64))) | (((__nm_blt(t_1250.clone(), t_1248.clone())) | (__nm_blt(__nm_bsub(t_1250.clone(), t_1248.clone()), t_1249.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1251 = (((__nm_btos(t_1248.clone())) as u64)).wrapping_add(((__nm_btos(t_1249.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_1248.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_1251)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1252 = __nm_sslice(&*{t_6.clone()}, ((__nm_btos(t_1248)) as u64), ((__nm_btos(t_1249)) as u64));
t_1253 = Big::S(24i64);
t_1254 = Big::S(12i64);
t_1255 = __nm_bofu(((__nm_sblen(&*{t_1252.clone()})) as u128));
if (((__nm_blt(t_1253.clone(), Big::S(0i64))) | (((__nm_blt(t_1254.clone(), Big::S(0i64))) | (((__nm_blt(t_1255.clone(), t_1253.clone())) | (__nm_blt(__nm_bsub(t_1255.clone(), t_1253.clone()), t_1254.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1256 = (((__nm_btos(t_1253.clone())) as u64)).wrapping_add(((__nm_btos(t_1254.clone())) as u64));
if ((((((__nm_sbound(&*{t_1252.clone()}, ((__nm_btos(t_1253.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1252.clone()}, t_1256)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1257 = __nm_sslice(&*{t_1252}, ((__nm_btos(t_1253)) as u64), ((__nm_btos(t_1254)) as u64));
t_1258 = __nm_cat(t_1247, &*{t_1257});
t_1259 = k_std_str_lower_ascii_e68674d5(t_1258);
t_1260 = Big::S(20i64);
t_1261 = Big::S(12i64);
t_1262 = __nm_bofu(((__nm_sblen(&*{t_1259.clone()})) as u128));
if (((__nm_blt(t_1260.clone(), Big::S(0i64))) | (((__nm_blt(t_1261.clone(), Big::S(0i64))) | (((__nm_blt(t_1262.clone(), t_1260.clone())) | (__nm_blt(__nm_bsub(t_1262.clone(), t_1260.clone()), t_1261.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_1263 = (((__nm_btos(t_1260.clone())) as u64)).wrapping_add(((__nm_btos(t_1261.clone())) as u64));
if ((((((__nm_sbound(&*{t_1259.clone()}, ((__nm_btos(t_1260.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_1259.clone()}, t_1263)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_1264 = __nm_sslice(&*{t_1259}, ((__nm_btos(t_1260)) as u64), ((__nm_btos(t_1261)) as u64));
t_1265 = __nm_cat(t_1204, &*{t_1264});
r_1266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1265)) };
} else {
r_1266 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
r_1267 = r_1266;
} else {
r_1267 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
r_1268 = r_1267;
} else {
r_1268 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
r_1269 = r_1268;
} else {
r_1269 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
r_1270 = r_1269;
}
r_1271 = r_1270;
}
r_1272 = r_1271;
}
r_1273 = r_1272;
} else {
r_1273 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
}
{ let __nm_s = r_1273;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_1274 = k_strata_kernel_debug_str_366768f8(t_6);
t_1275 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kb935ee4f();
t_1276 = __nm_cat(t_1274, &*{t_1275});
r_1280 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C1(t_1276)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1277 = __f0;
t_1278 = Tstrata_types_Uuid { f_0: v_1277 };
t_1279 = Tstrata_types_SegmentId { f_0: t_1278 };
r_1280 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C0(t_1279)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1280;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d3421c51::C0(__f0) => {
v_1281 = __f0;
t_1282 = { let mut __t = v_10; let __v = v_1281; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1284 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_1282)) };
}
__nm_Tstrata_types_Result_d3421c51::C1(__f0) => {
v_1283 = __f0;
r_1284 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1283)) };
}
_ => {
__nm_trap();
}
}
}
r_1286 = r_1284;
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
v_1285 = __f0;
r_1286 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1285)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_1286;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
v_1287 = __f0;
t_1288 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_1289 = k_std_set_of_array_5d69e94c_u(t_1288, v_1287);
t_1290 = k_std_set_elements_401a9c15(t_1289);
t_1291 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C1(t_1290)) };
r_1293 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_1291)) };
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
v_1292 = __f0;
r_1293 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(v_1292)) };
}
_ => {
__nm_trap();
}
}
}
r_1294 = r_1293;
}
r_1295 = r_1294;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1295;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_31c6ac90::C0(__f0) => {
v_1296 = __f0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1327 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1297 = __f0;
t_1298 = __nm_bofu((((v_1297.len() as u64)) as u128));
t_1299 = Big::S(0i64);
t_1300 = __nm_beq(t_1298, t_1299);
if (t_1300) != 0 {
r_1326 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0();
} else {
t_1301 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6();
t_1302 = t_1301;
t_1304 = 0u64;
t_1305 = (v_1297.len() as u64);
'l_L_1306: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1304) >= (t_1305)) as u8)) != 0 {
break 'l_L_1306;
} else {
}
t_1303 = v_1297[__nm_ix(t_1304)].clone();
{ let __nm_s = t_1302;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
v_1307 = __f0;
t_1308 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(t_1303);
{ let __nm_s = t_1308;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
v_1309 = __f0;
r_1312 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C0(v_1309)) };
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
v_1310 = __f0;
t_1311 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1310);
r_1312 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(t_1311)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1312;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
v_1313 = __f0;
t_1314 = { let mut __t = v_1307; let __v = v_1313; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1316 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_1314)) };
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
v_1315 = __f0;
r_1316 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1315)) };
}
_ => {
__nm_trap();
}
}
}
r_1318 = r_1316;
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
v_1317 = __f0;
r_1318 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1317)) };
}
_ => {
__nm_trap();
}
}
}
t_1302 = r_1318;
t_1304 = (t_1304).wrapping_add(1u64);
}
{ let __nm_s = t_1302;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
v_1319 = __f0;
t_1320 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_1321 = k_std_set_of_array_e20b57f9_u(t_1320, v_1319);
t_1322 = k_std_set_elements_107799d0(t_1321);
t_1323 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C1(t_1322)) };
r_1325 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_1323)) };
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
v_1324 = __f0;
r_1325 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(v_1324)) };
}
_ => {
__nm_trap();
}
}
}
r_1326 = r_1325;
}
r_1327 = r_1326;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1327;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35f0b83f::C0(__f0) => {
v_1328 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1355 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1329 = __f0;
t_1330 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79();
t_1331 = t_1330;
t_1333 = 0u64;
t_1334 = (v_1329.len() as u64);
'l_L_1335: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1333) >= (t_1334)) as u8)) != 0 {
break 'l_L_1335;
} else {
}
t_1332 = v_1329[__nm_ix(t_1333)].clone();
{ let __nm_s = t_1331;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
v_1336 = __f0;
t_1337 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_1332);
{ let __nm_s = t_1337;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_1338 = __f0;
r_1341 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C0(v_1338)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_1339 = __f0;
t_1340 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1339);
r_1341 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(t_1340)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1341;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
v_1342 = __f0;
t_1343 = { let mut __t = v_1336; let __v = v_1342; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1345 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_1343)) };
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
v_1344 = __f0;
r_1345 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1344)) };
}
_ => {
__nm_trap();
}
}
}
r_1347 = r_1345;
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
v_1346 = __f0;
r_1347 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1346)) };
}
_ => {
__nm_trap();
}
}
}
t_1331 = r_1347;
t_1333 = (t_1333).wrapping_add(1u64);
}
{ let __nm_s = t_1331;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
v_1348 = __f0;
t_1349 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1350 = k_std_set_of_array_d9fc5f50_u(t_1349, v_1348);
t_1351 = k_std_set_elements_f0e6db89(t_1350);
t_1352 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C1(t_1351)) };
r_1354 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_1352)) };
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
v_1353 = __f0;
r_1354 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C1(v_1353)) };
}
_ => {
__nm_trap();
}
}
}
r_1355 = r_1354;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1355;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b7cb754b::C0(__f0) => {
v_1356 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1421 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1357 = __f0;
t_1358 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a();
t_1359 = t_1358;
t_1361 = 0u64;
t_1362 = (v_1357.len() as u64);
'l_L_1363: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1361) >= (t_1362)) as u8)) != 0 {
break 'l_L_1363;
} else {
}
t_1360 = v_1357[__nm_ix(t_1361)].clone();
{ let __nm_s = t_1359;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
v_1364 = __f0;
t_1365 = k_strata_kernel_model_EventKind_new_6678b2bb(t_1360.clone());
{ let __nm_s = t_1365;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e73f096c::C0(__f0) => {
v_1366 = __f0;
t_1367 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaa5aff27();
t_1368 = k_std_str_starts_with_27c40306_u(t_1360.clone(), t_1367);
if (t_1368) != 0 {
t_1369 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kab372d8f();
t_1370 = k_strata_kernel_debug_str_366768f8(t_1360);
t_1371 = __nm_cat(t_1369, &*{t_1370});
t_1372 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ke10cf372();
t_1373 = __nm_cat(t_1371, &*{t_1372});
r_1400 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1373)) };
} else {
t_1376 = { let __c0 = t_1360.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_1374(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_1377 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1378 = k_std_array_any_2cbde623_u(t_1376, t_1377);
if (t_1378) != 0 {
r_1399 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C0(v_1366)) };
} else {
t_1379 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kab372d8f();
t_1380 = k_strata_kernel_debug_str_366768f8(t_1360);
t_1381 = __nm_cat(t_1379, &*{t_1380});
t_1382 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k2336a83d();
t_1383 = __nm_cat(t_1381, &*{t_1382});
t_1384 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1385 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc();
t_1386 = t_1385;
t_1388 = 0u64;
t_1389 = (t_1384.len() as u64);
'l_L_1390: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1388) >= (t_1389)) as u8)) != 0 {
break 'l_L_1390;
} else {
}
t_1387 = t_1384[__nm_ix(t_1388)].clone();
{ let __nm_s = t_1386;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1395 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1387)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1391 = __f0;
t_1392 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k54ff7de8();
t_1393 = __nm_cat(v_1391, &*{t_1392});
t_1394 = __nm_cat(t_1393, &*{t_1387});
r_1395 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1394)) };
}
_ => {
__nm_trap();
}
}
}
t_1386 = r_1395;
t_1388 = (t_1388).wrapping_add(1u64);
}
{ let __nm_s = t_1386;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1397 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_kc803538a();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1396 = __f0;
r_1397 = v_1396;
}
_ => {
__nm_trap();
}
}
}
t_1398 = __nm_cat(t_1383, &*{r_1397});
r_1399 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1398)) };
}
r_1400 = r_1399;
}
r_1407 = r_1400;
}
__nm_Tstrata_types_Result_e73f096c::C1(__f0) => {
v_1401 = __f0;
t_1402 = k_strata_kernel_debug_str_366768f8(t_1360);
t_1403 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9261b219();
t_1404 = __nm_cat(t_1402, &*{t_1403});
t_1405 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1401);
t_1406 = __nm_cat(t_1404, &*{t_1405});
r_1407 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1406)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1407;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e510a056::C0(__f0) => {
v_1408 = __f0;
t_1409 = { let mut __t = v_1364; let __v = v_1408; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1411 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_1409)) };
}
__nm_Tstrata_types_Result_e510a056::C1(__f0) => {
v_1410 = __f0;
r_1411 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C1(v_1410)) };
}
_ => {
__nm_trap();
}
}
}
r_1413 = r_1411;
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
v_1412 = __f0;
r_1413 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C1(v_1412)) };
}
_ => {
__nm_trap();
}
}
}
t_1359 = r_1413;
t_1361 = (t_1361).wrapping_add(1u64);
}
{ let __nm_s = t_1359;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
v_1414 = __f0;
t_1415 = { (Arc::new(move |_a0: Tstrata_types_EventKind| -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering> { k_strata_types_EventKind_cmp_9d83016f(_a0) }) as Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>) };
t_1416 = k_std_set_of_array_3ee1c7aa_u(t_1415, v_1414);
t_1417 = k_std_set_elements_0b8e40ca(t_1416);
t_1418 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C1(t_1417)) };
r_1420 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_1418)) };
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
v_1419 = __f0;
r_1420 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C1(v_1419)) };
}
_ => {
__nm_trap();
}
}
}
r_1421 = r_1420;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1421;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c0ed982e::C0(__f0) => {
v_1422 = __f0;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_1452 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5();
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1423 = __f0;
t_1424 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46();
t_1425 = t_1424;
t_1427 = 0u64;
t_1428 = (v_1423.len() as u64);
'l_L_1429: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1427) >= (t_1428)) as u8)) != 0 {
break 'l_L_1429;
} else {
}
t_1426 = v_1423[__nm_ix(t_1427)].clone();
{ let __nm_s = t_1425;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_1430 = __f0;
t_1431 = k_std_str_char_len_96e96389(t_1426.clone());
t_1432 = Big::S(0i64);
t_1433 = __nm_beq(t_1431, t_1432);
t_1434 = Big::S(96i64);
t_1435 = k_std_str_char_len_96e96389(t_1426.clone());
t_1436 = __nm_blt(t_1434, t_1435);
t_1437 = ((t_1433) | (t_1436));
if (t_1437) != 0 {
r_1438 = k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03();
} else {
r_1438 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1426)) };
}
{ let __nm_s = r_1438;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1439 = __f0;
t_1440 = { let mut __t = v_1430; let __v = v_1439; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1442 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_1440)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1441 = __f0;
r_1442 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1441)) };
}
_ => {
__nm_trap();
}
}
}
r_1444 = r_1442;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_1443 = __f0;
r_1444 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1443)) };
}
_ => {
__nm_trap();
}
}
}
t_1425 = r_1444;
t_1427 = (t_1427).wrapping_add(1u64);
}
{ let __nm_s = t_1425;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_1445 = __f0;
t_1446 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1447 = k_std_set_of_array_7ceb5b19_u(t_1446, v_1445);
t_1448 = k_std_set_elements_d9bfcab4(t_1447);
t_1449 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_1448)) };
r_1451 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_1449)) };
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_1450 = __f0;
r_1451 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C1(v_1450)) };
}
_ => {
__nm_trap();
}
}
}
r_1452 = r_1451;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1452;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ec18d034::C0(__f0) => {
v_1453 = __f0;
t_1454 = Tstrata_types_Selector { f_0: v_1356, f_1: v_1422, f_2: v_1296, f_3: v_1328, f_4: v_1453 };
r_1456 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C0(t_1454)) };
}
__nm_Tstrata_types_Result_ec18d034::C1(__f0) => {
v_1455 = __f0;
r_1456 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1455)) };
}
_ => {
__nm_trap();
}
}
}
r_1458 = r_1456;
}
__nm_Tstrata_types_Result_c0ed982e::C1(__f0) => {
v_1457 = __f0;
r_1458 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1457)) };
}
_ => {
__nm_trap();
}
}
}
r_1460 = r_1458;
}
__nm_Tstrata_types_Result_b7cb754b::C1(__f0) => {
v_1459 = __f0;
r_1460 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1459)) };
}
_ => {
__nm_trap();
}
}
}
r_1462 = r_1460;
}
__nm_Tstrata_types_Result_35f0b83f::C1(__f0) => {
v_1461 = __f0;
r_1462 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1461)) };
}
_ => {
__nm_trap();
}
}
}
r_1464 = r_1462;
}
__nm_Tstrata_types_Result_31c6ac90::C1(__f0) => {
v_1463 = __f0;
r_1464 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1463)) };
}
_ => {
__nm_trap();
}
}
}
return r_1464;
}

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e__nm_init() -> Tstrata_types_Result_31c6ac90 {
return Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(Arc::new(String::from("segments names no segment")))) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e() -> Tstrata_types_Result_31c6ac90 { __nm_konst(10745993787516733662u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k144b6d1e__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79__nm_init() -> Tstrata_types_Result_1842ade8 {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
return Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79() -> Tstrata_types_Result_1842ade8 { __nm_konst(16161948954018156576u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k20cacd79__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k2336a83d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not emitted; the kinds are "));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k2336a83d() -> Arc<String> { __nm_konst(724389391961422532u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k2336a83d", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k2336a83d__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46__nm_init() -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46() -> Tstrata_types_Result_e190b6db { __nm_konst(9223168798914483439u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k34f6bd46__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5__nm_init() -> Tstrata_types_Result_ec18d034 {
let mut t_0: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
t_0 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
return Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5() -> Tstrata_types_Result_ec18d034 { __nm_konst(385490727105821478u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k417736c5__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421__nm_init() -> Tstrata_types_Result_b7cb754b {
let mut t_0: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
t_0 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C0) };
return Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421() -> Tstrata_types_Result_b7cb754b { __nm_konst(12937681566611373863u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k53d57421__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k54ff7de8__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k54ff7de8() -> Arc<String> { __nm_konst(9541866620466658893u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k54ff7de8", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k54ff7de8__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee() -> Arc<String> { __nm_konst(11686729075174760571u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5951a6ee__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33__nm_init() -> Tstrata_types_Result_c0ed982e {
let mut t_0: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
t_0 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C0) };
return Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33() -> Tstrata_types_Result_c0ed982e { __nm_konst(8431897178893099886u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k5fca1f33__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4__nm_init() -> Tstrata_types_Result_35f0b83f {
let mut t_0: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
t_0 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C0) };
return Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4() -> Tstrata_types_Result_35f0b83f { __nm_konst(725332764331976683u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k7ee297b4__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k85ce831a__nm_init() -> Arc<String> {
return Arc::new(String::from("urn:uuid:"));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k85ce831a() -> Arc<String> { __nm_konst(12946037389970882409u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k85ce831a", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k85ce831a__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9261b219__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an event kind: "));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9261b219() -> Arc<String> { __nm_konst(14793236592845987293u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9261b219", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9261b219__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6__nm_init() -> Tstrata_types_Result_eb948ebf {
let mut t_0: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_LedgerUnit>::new());
return Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6() -> Tstrata_types_Result_eb948ebf { __nm_konst(16673396283278378563u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k95a52ea6__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f__nm_init() -> Tstrata_types_Result_78445723 {
let mut t_0: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
return Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f() -> Tstrata_types_Result_78445723 { __nm_konst(3896082788306899230u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f", k_strata_substrate_subscribe_Selector_from_db4326ae_u_k9758fd6f__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc() -> Tstd_Option_ac72a09a { __nm_konst(18222028722070699258u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc", k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka1c763dc__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("a transition name is one to 96 characters")))) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03() -> Tstrata_types_Result_bf59562b { __nm_konst(13944035193481579526u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03", k_strata_substrate_subscribe_Selector_from_db4326ae_u_ka2f0ff03__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaa5aff27__nm_init() -> Arc<String> {
return Arc::new(String::from("app."));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaa5aff27() -> Arc<String> { __nm_konst(10066653696233263054u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaa5aff27", k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaa5aff27__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kab372d8f__nm_init() -> Arc<String> {
return Arc::new(String::from("the event kind "));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kab372d8f() -> Arc<String> { __nm_konst(10277134985792613727u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_kab372d8f", k_strata_substrate_subscribe_Selector_from_db4326ae_u_kab372d8f__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae__nm_init() -> Tstrata_types_Result_31c6ac90 {
let mut t_0: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
t_0 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C0) };
return Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae() -> Tstrata_types_Result_31c6ac90 { __nm_konst(5780214959171609110u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae", k_strata_substrate_subscribe_Selector_from_db4326ae_u_kaf56baae__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kb935ee4f__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a segment id"));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kb935ee4f() -> Arc<String> { __nm_konst(15583000650851450996u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_kb935ee4f", k_strata_substrate_subscribe_Selector_from_db4326ae_u_kb935ee4f__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kc803538a__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kc803538a() -> Arc<String> { __nm_konst(15018689725217687244u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_kc803538a", k_strata_substrate_subscribe_Selector_from_db4326ae_u_kc803538a__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a__nm_init() -> Tstrata_types_Result_35d47933 {
let mut t_0: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_EventKind>::new());
return Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_0)) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a() -> Tstrata_types_Result_35d47933 { __nm_konst(9553111164445519798u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a", k_strata_substrate_subscribe_Selector_from_db4326ae_u_kcdb7166a__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0__nm_init() -> Tstrata_types_Result_35f0b83f {
return Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(Arc::new(String::from("units names no unit, so it would match nothing")))) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0() -> Tstrata_types_Result_35f0b83f { __nm_konst(12558619344279251425u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0", k_strata_substrate_subscribe_Selector_from_db4326ae_u_kceb41cb0__nm_init) }

fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_ke10cf372__nm_init() -> Arc<String> {
return Arc::new(String::from(" is declared by the tenant, and the kernel has no declare-event-kind or emit-event, so no tenant kind is emitted"));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_ke10cf372() -> Arc<String> { __nm_konst(9752302416359414024u64, "k_strata_substrate_subscribe_Selector_from_db4326ae_u_ke10cf372", k_strata_substrate_subscribe_Selector_from_db4326ae_u_ke10cf372__nm_init) }

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_114(mut a0: u8) -> u8 {
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: u8 = 0u8;
let mut t_118: Big = Big::default();
let mut t_119: Big = Big::default();
let mut t_120: u8 = 0u8;
let mut t_121: u8 = 0u8;
let mut t_122: Big = Big::default();
let mut t_123: Big = Big::default();
let mut t_124: u8 = 0u8;
let mut t_125: Big = Big::default();
let mut t_126: Big = Big::default();
let mut t_127: u8 = 0u8;
let mut t_128: u8 = 0u8;
let mut t_129: u8 = 0u8;
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: u8 = 0u8;
let mut t_133: Big = Big::default();
let mut t_134: Big = Big::default();
let mut t_135: u8 = 0u8;
let mut t_136: u8 = 0u8;
t_115 = Big::S(48i64);
t_116 = __nm_bofu(((a0) as u128));
t_117 = __nm_ble(t_115, t_116);
t_118 = __nm_bofu(((a0) as u128));
t_119 = Big::S(57i64);
t_120 = __nm_ble(t_118, t_119);
t_121 = ((t_117) & (t_120));
t_122 = Big::S(65i64);
t_123 = __nm_bofu(((a0) as u128));
t_124 = __nm_ble(t_122, t_123);
t_125 = __nm_bofu(((a0) as u128));
t_126 = Big::S(70i64);
t_127 = __nm_ble(t_125, t_126);
t_128 = ((t_124) & (t_127));
t_129 = ((t_121) | (t_128));
t_130 = Big::S(97i64);
t_131 = __nm_bofu(((a0) as u128));
t_132 = __nm_ble(t_130, t_131);
t_133 = __nm_bofu(((a0) as u128));
t_134 = Big::S(102i64);
t_135 = __nm_ble(t_133, t_134);
t_136 = ((t_132) & (t_135));
return ((t_129) | (t_136));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_1374(mut cp_1375: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_1375});
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_15(mut a0: u8) -> u8 {
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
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

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_421(mut a0: u8) -> u8 {
let mut t_422: Big = Big::default();
let mut t_423: Big = Big::default();
let mut t_424: u8 = 0u8;
let mut t_425: Big = Big::default();
let mut t_426: Big = Big::default();
let mut t_427: u8 = 0u8;
let mut t_428: u8 = 0u8;
let mut t_429: Big = Big::default();
let mut t_430: Big = Big::default();
let mut t_431: u8 = 0u8;
let mut t_432: Big = Big::default();
let mut t_433: Big = Big::default();
let mut t_434: u8 = 0u8;
let mut t_435: u8 = 0u8;
let mut t_436: u8 = 0u8;
let mut t_437: Big = Big::default();
let mut t_438: Big = Big::default();
let mut t_439: u8 = 0u8;
let mut t_440: Big = Big::default();
let mut t_441: Big = Big::default();
let mut t_442: u8 = 0u8;
let mut t_443: u8 = 0u8;
t_422 = Big::S(48i64);
t_423 = __nm_bofu(((a0) as u128));
t_424 = __nm_ble(t_422, t_423);
t_425 = __nm_bofu(((a0) as u128));
t_426 = Big::S(57i64);
t_427 = __nm_ble(t_425, t_426);
t_428 = ((t_424) & (t_427));
t_429 = Big::S(65i64);
t_430 = __nm_bofu(((a0) as u128));
t_431 = __nm_ble(t_429, t_430);
t_432 = __nm_bofu(((a0) as u128));
t_433 = Big::S(70i64);
t_434 = __nm_ble(t_432, t_433);
t_435 = ((t_431) & (t_434));
t_436 = ((t_428) | (t_435));
t_437 = Big::S(97i64);
t_438 = __nm_bofu(((a0) as u128));
t_439 = __nm_ble(t_437, t_438);
t_440 = __nm_bofu(((a0) as u128));
t_441 = Big::S(102i64);
t_442 = __nm_ble(t_440, t_441);
t_443 = ((t_439) & (t_442));
return ((t_436) | (t_443));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_874(mut a0: u8) -> u8 {
let mut t_875: Big = Big::default();
let mut t_876: Big = Big::default();
let mut t_877: u8 = 0u8;
let mut t_878: Big = Big::default();
let mut t_879: Big = Big::default();
let mut t_880: u8 = 0u8;
let mut t_881: u8 = 0u8;
let mut t_882: Big = Big::default();
let mut t_883: Big = Big::default();
let mut t_884: u8 = 0u8;
let mut t_885: Big = Big::default();
let mut t_886: Big = Big::default();
let mut t_887: u8 = 0u8;
let mut t_888: u8 = 0u8;
let mut t_889: u8 = 0u8;
let mut t_890: Big = Big::default();
let mut t_891: Big = Big::default();
let mut t_892: u8 = 0u8;
let mut t_893: Big = Big::default();
let mut t_894: Big = Big::default();
let mut t_895: u8 = 0u8;
let mut t_896: u8 = 0u8;
t_875 = Big::S(48i64);
t_876 = __nm_bofu(((a0) as u128));
t_877 = __nm_ble(t_875, t_876);
t_878 = __nm_bofu(((a0) as u128));
t_879 = Big::S(57i64);
t_880 = __nm_ble(t_878, t_879);
t_881 = ((t_877) & (t_880));
t_882 = Big::S(65i64);
t_883 = __nm_bofu(((a0) as u128));
t_884 = __nm_ble(t_882, t_883);
t_885 = __nm_bofu(((a0) as u128));
t_886 = Big::S(70i64);
t_887 = __nm_ble(t_885, t_886);
t_888 = ((t_884) & (t_887));
t_889 = ((t_881) | (t_888));
t_890 = Big::S(97i64);
t_891 = __nm_bofu(((a0) as u128));
t_892 = __nm_ble(t_890, t_891);
t_893 = __nm_bofu(((a0) as u128));
t_894 = Big::S(102i64);
t_895 = __nm_ble(t_893, t_894);
t_896 = ((t_892) & (t_895));
return ((t_889) | (t_896));
}

pub fn k_strata_substrate_subscribe_admit_51644478(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9> { k_strata_substrate_subscribe_admit_51644478_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>>) };
}

fn k_strata_substrate_subscribe_admit_51644478_kc095a93d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_substrate_subscribe_admit_51644478_kc095a93d() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(17709825522504600676u64, "k_strata_substrate_subscribe_admit_51644478_kc095a93d", k_strata_substrate_subscribe_admit_51644478_kc095a93d__nm_init) }

pub fn k_strata_substrate_subscribe_admit_51644478_l_0(mut cp_7: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9> {
return { let __c0 = a0; let __c1 = cp_7; (Arc::new(move |_a0: Tstrata_types_Selector| -> Tstrata_types_Result_bf6b37d9 { k_strata_substrate_subscribe_admit_51644478_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>) };
}

pub fn k_strata_substrate_subscribe_admit_51644478_l_1(mut cp_3: Tstrata_types_Principal, mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9 {
let mut v_2: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut r_6: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d074abfb::C0 => {
r_6 = k_strata_substrate_subscribe_admit_51644478_kc095a93d();
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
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
let mut v_0: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut r_2: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
{ let __nm_s = a2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d074abfb::C0 => {
r_2 = k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67();
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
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

pub fn k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(16017648519248574816u64, "k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67", k_strata_substrate_subscribe_admit_51644478_u_k8c3efc67__nm_init) }

pub fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u(mut a0: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_TenantState, mut a3: Big) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut x_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_8: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_18: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_25: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_26: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut tcp_a1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut tcp_a2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut tcp_a3: Big = Big::default();
'l_tail: loop {
__nm_tick("strata.substrate.subscribe.admit/loop0");
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_blt(a3.clone(), t_0);
if (t_1) != 0 {
t_2 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a3.clone(), Big::S(0i64))) | (__nm_ble(t_2, a3.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.admit/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_3 = a0[__nm_ix(((__nm_btos(a3.clone())) as u64))].clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = a2.f_5.f_1.clone();
t_6 = k_std_map_has_603daa88_u(t_4, t_5, x_3.clone());
if (t_6) != 0 {
t_7 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k83996fba();
t_8 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(x_3.clone())) };
t_9 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a2.clone(), a1.clone(), t_7, t_8);
if (t_9) != 0 {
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
t_12 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kbc44eaf2();
t_13 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_ka4a46fc8();
t_14 = __nm_cat(t_13, &*{x_3.f_0});
t_15 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k0826109c();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_16);
r_18 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_17)) };
}
r_25 = r_18;
} else {
t_19 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kbc44eaf2();
t_20 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_ka4a46fc8();
t_21 = __nm_cat(t_20, &*{x_3.f_0});
t_22 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k0826109c();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_23);
r_25 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_24)) };
}
r_26 = r_25;
} else {
r_26 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238();
}
return r_26;
}
}

fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k0826109c__nm_init() -> Arc<String> {
return Arc::new(String::from(" have no audience that includes the subscriber"));
}

pub fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k0826109c() -> Arc<String> { __nm_konst(5760348041438788133u64, "k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k0826109c", k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k0826109c__nm_init) }

fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k83996fba__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k83996fba() -> Tstrata_types_Action { __nm_konst(10161976721642900529u64, "k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k83996fba", k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_k83996fba__nm_init) }

fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_ka4a46fc8__nm_init() -> Arc<String> {
return Arc::new(String::from("the events of "));
}

pub fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_ka4a46fc8() -> Arc<String> { __nm_konst(12289688091844843089u64, "k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_ka4a46fc8", k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_ka4a46fc8__nm_init) }

fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kbc44eaf2__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C30) };
}

pub fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kbc44eaf2() -> Tstrata_types_ErrorKind { __nm_konst(1860593738393006114u64, "k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kbc44eaf2", k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kbc44eaf2__nm_init) }

fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(14551415759849604180u64, "k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238", k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u_kf5360238__nm_init) }

pub fn k_strata_substrate_subscribe_emitted_kinds_35f865e0(mut a0: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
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
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("TenantCreated")); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("SchemaChanged")); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("MemberChanged")); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("RecordCreated")); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("RecordUpdated")); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("RecordDeleted")); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::new(String::from("AutomationSuspended")); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::new(String::from("SettingChanged")); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
return { let mut __t = t_8; let __v = Arc::new(String::from("LedgerEntryPosted")); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
}

pub fn k_strata_substrate_subscribe_emitted_kinds_35f865e0_kc2f9104a() -> Arc<Vec<Arc<String>>> { __nm_konst(16523049540845228815u64, "k_strata_substrate_subscribe_emitted_kinds_35f865e0_kc2f9104a", k_strata_substrate_subscribe_emitted_kinds_35f865e0_kc2f9104a__nm_init) }

pub fn k_strata_substrate_subscribe_kebab_88d355f9(mut a0: Arc<String>) -> Arc<String> {
let mut x_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_2: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_3: u32 = 0u32;
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut r_20: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_21: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_22: Big = Big::default();
let mut t_23: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut r_28: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut x_29: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
x_0 = k_std_str_chars_34ebed42(a0);
t_1 = k_strata_substrate_subscribe_kebab_88d355f9_k228ef986();
t_2 = t_1;
t_4 = 0u64;
t_5 = (x_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.subscribe.kebab");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = x_0[__nm_ix(t_4)].clone();
t_7 = k_std_char_is_ascii_upper_b365f6bf(t_3);
if (t_7) != 0 {
t_8 = Big::S(0i64);
t_9 = __nm_blt(t_8, t_2.f_1.clone());
if (t_9) != 0 {
t_10 = k_strata_substrate_subscribe_kebab_88d355f9_k7f9ed626();
t_11 = __nm_cat(t_2.f_0, &*{t_10});
t_12 = k_std_char_to_lowercase_a5a47ab2(t_3);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_2.f_1, t_14);
r_20 = Tstd_Tuple2_4b9ecb9a { f_0: t_13, f_1: t_15 };
} else {
t_16 = k_std_char_to_lowercase_a5a47ab2(t_3);
t_17 = __nm_cat(t_2.f_0, &*{t_16});
t_18 = Big::S(1i64);
t_19 = __nm_badd(t_2.f_1, t_18);
r_20 = Tstd_Tuple2_4b9ecb9a { f_0: t_17, f_1: t_19 };
}
r_28 = r_20;
} else {
t_21 = k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82();
t_22 = k_std_char_code_b1b749bb(t_3);
t_23 = { let mut __t = t_21; let __v = t_22; __nm_push("strata.substrate.subscribe.kebab", &mut __t, __v); __t };
t_24 = k_std_unicode_encode_7dd1ca56(t_23);
t_25 = __nm_cat(t_2.f_0, &*{t_24});
t_26 = Big::S(1i64);
t_27 = __nm_badd(t_2.f_1, t_26);
r_28 = Tstd_Tuple2_4b9ecb9a { f_0: t_25, f_1: t_27 };
}
t_2 = r_28;
t_4 = (t_4).wrapping_add(1u64);
}
x_29 = t_2;
return x_29.f_0;
}

fn k_strata_substrate_subscribe_kebab_88d355f9_k228ef986__nm_init() -> Tstd_Tuple2_4b9ecb9a {
let mut t_0: Big = Big::default();
t_0 = Big::S(0i64);
return Tstd_Tuple2_4b9ecb9a { f_0: Arc::new(String::new()), f_1: t_0 };
}

pub fn k_strata_substrate_subscribe_kebab_88d355f9_k228ef986() -> Tstd_Tuple2_4b9ecb9a { __nm_konst(8737944091799620095u64, "k_strata_substrate_subscribe_kebab_88d355f9_k228ef986", k_strata_substrate_subscribe_kebab_88d355f9_k228ef986__nm_init) }

fn k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82() -> Arc<Vec<Big>> { __nm_konst(2146996771664415941u64, "k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82", k_strata_substrate_subscribe_kebab_88d355f9_k2c65bc82__nm_init) }

fn k_strata_substrate_subscribe_kebab_88d355f9_k7f9ed626__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_substrate_subscribe_kebab_88d355f9_k7f9ed626() -> Arc<String> { __nm_konst(17508923721262270704u64, "k_strata_substrate_subscribe_kebab_88d355f9_k7f9ed626", k_strata_substrate_subscribe_kebab_88d355f9_k7f9ed626__nm_init) }

pub fn k_strata_substrate_subscribe_kind_of_e1c74888(mut a0: Tstrata_types_EventBody) -> Arc<String> {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_13: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_18: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut v_21: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_22: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_26: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_27: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_28: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_29: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_30: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_31: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_32: u64 = 0u64;
let mut v_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut r_35: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_substrate_subscribe_kind_of_e1c74888_k825ad782();
r_35 = k_strata_substrate_subscribe_kebab_88d355f9(t_1);
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
t_5 = k_strata_substrate_subscribe_kind_of_e1c74888_kc8ff667e();
r_35 = k_strata_substrate_subscribe_kebab_88d355f9(t_5);
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
t_8 = k_strata_substrate_subscribe_kind_of_e1c74888_kb46c6c49();
r_35 = k_strata_substrate_subscribe_kebab_88d355f9(t_8);
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_9 = __f0;
t_10 = k_strata_substrate_subscribe_kind_of_e1c74888_kb30262e6();
r_35 = k_strata_substrate_subscribe_kebab_88d355f9(t_10);
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
t_14 = k_strata_substrate_subscribe_kind_of_e1c74888_k4d45661a();
r_35 = k_strata_substrate_subscribe_kebab_88d355f9(t_14);
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_15 = __f0;
t_16 = k_strata_substrate_subscribe_kind_of_e1c74888_kae7b7b6b();
r_35 = k_strata_substrate_subscribe_kebab_88d355f9(t_16);
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
t_20 = k_strata_substrate_subscribe_kind_of_e1c74888_k3eceee5c();
r_35 = k_strata_substrate_subscribe_kebab_88d355f9(t_20);
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
t_24 = k_strata_substrate_subscribe_kind_of_e1c74888_kc07adae7();
r_35 = k_strata_substrate_subscribe_kebab_88d355f9(t_24);
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
v_29 = __f4;
v_30 = __f5;
v_31 = __f6;
v_32 = __f7;
v_33 = __f8;
t_34 = k_strata_substrate_subscribe_kind_of_e1c74888_kb5be3c66();
r_35 = k_strata_substrate_subscribe_kebab_88d355f9(t_34);
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

fn k_strata_substrate_subscribe_kind_of_e1c74888_k3eceee5c__nm_init() -> Arc<String> {
return Arc::new(String::from("AutomationSuspended"));
}

pub fn k_strata_substrate_subscribe_kind_of_e1c74888_k3eceee5c() -> Arc<String> { __nm_konst(17491374766684989852u64, "k_strata_substrate_subscribe_kind_of_e1c74888_k3eceee5c", k_strata_substrate_subscribe_kind_of_e1c74888_k3eceee5c__nm_init) }

fn k_strata_substrate_subscribe_kind_of_e1c74888_k4d45661a__nm_init() -> Arc<String> {
return Arc::new(String::from("RecordUpdated"));
}

pub fn k_strata_substrate_subscribe_kind_of_e1c74888_k4d45661a() -> Arc<String> { __nm_konst(5809740448042398116u64, "k_strata_substrate_subscribe_kind_of_e1c74888_k4d45661a", k_strata_substrate_subscribe_kind_of_e1c74888_k4d45661a__nm_init) }

fn k_strata_substrate_subscribe_kind_of_e1c74888_k825ad782__nm_init() -> Arc<String> {
return Arc::new(String::from("TenantCreated"));
}

pub fn k_strata_substrate_subscribe_kind_of_e1c74888_k825ad782() -> Arc<String> { __nm_konst(595044441297993636u64, "k_strata_substrate_subscribe_kind_of_e1c74888_k825ad782", k_strata_substrate_subscribe_kind_of_e1c74888_k825ad782__nm_init) }

fn k_strata_substrate_subscribe_kind_of_e1c74888_kae7b7b6b__nm_init() -> Arc<String> {
return Arc::new(String::from("RecordDeleted"));
}

pub fn k_strata_substrate_subscribe_kind_of_e1c74888_kae7b7b6b() -> Arc<String> { __nm_konst(13409502759750545439u64, "k_strata_substrate_subscribe_kind_of_e1c74888_kae7b7b6b", k_strata_substrate_subscribe_kind_of_e1c74888_kae7b7b6b__nm_init) }

fn k_strata_substrate_subscribe_kind_of_e1c74888_kb30262e6__nm_init() -> Arc<String> {
return Arc::new(String::from("RecordCreated"));
}

pub fn k_strata_substrate_subscribe_kind_of_e1c74888_kb30262e6() -> Arc<String> { __nm_konst(14283024819861936906u64, "k_strata_substrate_subscribe_kind_of_e1c74888_kb30262e6", k_strata_substrate_subscribe_kind_of_e1c74888_kb30262e6__nm_init) }

fn k_strata_substrate_subscribe_kind_of_e1c74888_kb46c6c49__nm_init() -> Arc<String> {
return Arc::new(String::from("MemberChanged"));
}

pub fn k_strata_substrate_subscribe_kind_of_e1c74888_kb46c6c49() -> Arc<String> { __nm_konst(16752960465844435785u64, "k_strata_substrate_subscribe_kind_of_e1c74888_kb46c6c49", k_strata_substrate_subscribe_kind_of_e1c74888_kb46c6c49__nm_init) }

fn k_strata_substrate_subscribe_kind_of_e1c74888_kb5be3c66__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerEntryPosted"));
}

pub fn k_strata_substrate_subscribe_kind_of_e1c74888_kb5be3c66() -> Arc<String> { __nm_konst(3546020785596650891u64, "k_strata_substrate_subscribe_kind_of_e1c74888_kb5be3c66", k_strata_substrate_subscribe_kind_of_e1c74888_kb5be3c66__nm_init) }

fn k_strata_substrate_subscribe_kind_of_e1c74888_kc07adae7__nm_init() -> Arc<String> {
return Arc::new(String::from("SettingChanged"));
}

pub fn k_strata_substrate_subscribe_kind_of_e1c74888_kc07adae7() -> Arc<String> { __nm_konst(11989094242475489332u64, "k_strata_substrate_subscribe_kind_of_e1c74888_kc07adae7", k_strata_substrate_subscribe_kind_of_e1c74888_kc07adae7__nm_init) }

fn k_strata_substrate_subscribe_kind_of_e1c74888_kc8ff667e__nm_init() -> Arc<String> {
return Arc::new(String::from("SchemaChanged"));
}

pub fn k_strata_substrate_subscribe_kind_of_e1c74888_kc8ff667e() -> Arc<String> { __nm_konst(8108021498218893618u64, "k_strata_substrate_subscribe_kind_of_e1c74888_kc8ff667e", k_strata_substrate_subscribe_kind_of_e1c74888_kc8ff667e__nm_init) }

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> { k_strata_substrate_subscribe_notice_9b3ad2f7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>>) };
}

fn k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb__nm_init() -> Tstrata_types_Coverage {
let mut t_0: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = k_std_set_empty_e303dcfe();
return Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_0)) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb() -> Tstrata_types_Coverage { __nm_konst(16638111475536104724u64, "k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb", k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb__nm_init) }

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_0(mut cp_10: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_10; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_notice_9b3ad2f7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_1(mut cp_8: Tstrata_types_TenantState, mut cp_9: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_notice_9b3ad2f7_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_Selector, mut a0: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut t_4: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_5: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
t_4 = k_strata_substrate_subscribe_notice_9b3ad2f7_k47b2d2fb();
t_5 = Tstrata_kernel_rules_Lookup { f_0: cp_3, f_1: t_4 };
return k_strata_substrate_subscribe_notice_with_f586b1a7_u(t_5, cp_6, cp_7, a0);
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut t_0: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_1: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
t_0 = k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478();
t_1 = Tstrata_kernel_rules_Lookup { f_0: a0, f_1: t_0 };
return k_strata_substrate_subscribe_notice_with_f586b1a7_u(t_1, a1, a2, a3);
}

fn k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478__nm_init() -> Tstrata_types_Coverage {
let mut t_0: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = k_std_set_empty_e303dcfe();
return Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_0)) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478() -> Tstrata_types_Coverage { __nm_konst(3693051247506758319u64, "k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478", k_strata_substrate_subscribe_notice_9b3ad2f7_u_k4dbce478__nm_init) }

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> { k_strata_substrate_subscribe_notice_in_5d135ff3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>>) };
}

fn k_strata_substrate_subscribe_notice_in_5d135ff3_k695d8259__nm_init() -> Tstd_Option_01c4cef1 {
return Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_k695d8259() -> Tstd_Option_01c4cef1 { __nm_konst(6771823480984025696u64, "k_strata_substrate_subscribe_notice_in_5d135ff3_k695d8259", k_strata_substrate_subscribe_notice_in_5d135ff3_k695d8259__nm_init) }

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_0(mut cp_11: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_11; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_notice_in_5d135ff3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_1(mut cp_9: Tstrata_types_State, mut cp_10: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_9; let __c1 = cp_10; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_notice_in_5d135ff3_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_2(mut cp_3: Tstrata_types_State, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_Selector, mut a0: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut v_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_5: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut r_8: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
{ let __nm_s = cp_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_8 = k_strata_substrate_subscribe_notice_in_5d135ff3_k695d8259();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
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
let mut v_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut r_2: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_2 = k_strata_substrate_subscribe_notice_in_5d135ff3_u_k8e4e4a8d();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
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

fn k_strata_substrate_subscribe_notice_in_5d135ff3_u_k8e4e4a8d__nm_init() -> Tstd_Option_01c4cef1 {
return Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_u_k8e4e4a8d() -> Tstd_Option_01c4cef1 { __nm_konst(16914934683522009613u64, "k_strata_substrate_subscribe_notice_in_5d135ff3_u_k8e4e4a8d", k_strata_substrate_subscribe_notice_in_5d135ff3_u_k8e4e4a8d__nm_init) }

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut x_7: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut x_16: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_17: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut v_22: Arc<String> = Arc::new(String::new());
let mut v_23: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_25: u64 = 0u64;
let mut t_26: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut v_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_28: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_31: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_32: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_33: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_35: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut x_38: u8 = 0u8;
let mut v_39: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_40: u8 = 0u8;
let mut x_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut r_43: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_44: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_49: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_50: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_51: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_52: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_59: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_60: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_61: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_62: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_63: u8 = 0u8;
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut t_66: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_67: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_68: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_69: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_70: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_71: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_72: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_73: Arc<String> = Arc::new(String::new());
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_75: Tstrata_types_Result_a3385c0e = Tstrata_types_Result_a3385c0e::__nm_zero();
let mut v_76: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_77: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_78: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_79: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_80: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_81: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut v_82: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_83: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut r_84: u8 = 0u8;
let mut r_85: u8 = 0u8;
let mut r_86: u8 = 0u8;
let mut v_87: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_88: u8 = 0u8;
let mut r_89: u8 = 0u8;
let mut t_90: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_91: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_92: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_93: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_94: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_95: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_96: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_97: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_98: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_99: u64 = 0u64;
let mut v_100: Arc<String> = Arc::new(String::new());
let mut t_101: u8 = 0u8;
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: u8 = 0u8;
let mut r_104: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_105: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_106: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_107: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_108: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_109: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
x_7 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
x_16 = { let __c0 = a0.clone(); let __c1 = a1.clone(); let __c2 = a3.f_3.clone(); (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_8(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_17 = a0.f_0.f_0.clone();
t_18 = k_strata_types_TenantId_eq_dc38ce95_u(a3.f_0.clone(), t_17);
t_19 = ((t_18) ^ (1u8));
if (t_19) != 0 {
r_109 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
} else {
t_20 = k_strata_substrate_subscribe_Selector_admi_6ca3aded_u(a2, a3.clone());
t_21 = ((t_20) ^ (1u8));
if (t_21) != 0 {
r_108 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
} else {
{ let __nm_s = a3.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_22 = __f0;
r_107 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
t_26 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C2(v_23.f_0)) };
r_107 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_26)) };
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_37 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_37 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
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
__nm_trap();
}
}
}
x_38 = r_37;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_40 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_40 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_39 = __f0;
r_40 = k_strata_types_PrincipalId_eq_f32e258b_u(v_39, v_27);
}
_ => {
__nm_trap();
}
}
}
x_41 = r_40;
t_42 = ((x_38) | (x_41));
if (t_42) != 0 {
r_43 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2();
} else {
r_43 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
}
r_107 = r_43;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_44 = __f0;
t_45 = (&*(x_7))(v_44.f_1.clone());
t_46 = (&*(x_16))(v_44.clone());
t_47 = ((t_45) & (t_46));
if (t_47) != 0 {
t_48 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C0(v_44.f_1, v_44.f_0, v_44.f_2)) };
r_49 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_48)) };
} else {
r_49 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
}
r_107 = r_49;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_50 = __f0;
v_51 = __f1;
v_52 = __f2;
t_53 = (&*(x_7))(v_51.f_1.clone());
t_54 = ((t_53) ^ (1u8));
if (t_54) != 0 {
r_61 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
} else {
t_55 = (&*(x_16.clone()))(v_51.clone());
if (t_55) != 0 {
t_56 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C0(v_51.f_1, v_51.f_0, v_51.f_2)) };
r_60 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_56)) };
} else {
t_57 = (&*(x_16))(v_50);
if (t_57) != 0 {
t_58 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C1(v_51.f_1, v_51.f_0)) };
r_59 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_58)) };
} else {
r_59 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
}
r_60 = r_59;
}
r_61 = r_60;
}
r_107 = r_61;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_62 = __f0;
t_63 = (&*(x_7))(v_62.f_1.clone());
t_64 = (&*(x_16))(v_62.clone());
t_65 = ((t_63) & (t_64));
if (t_65) != 0 {
t_66 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C1(v_62.f_1, v_62.f_0)) };
r_67 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_66)) };
} else {
r_67 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
}
r_107 = r_67;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_68 = __f0;
v_69 = __f1;
v_70 = __f2;
r_107 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_71 = __f0;
v_72 = __f1;
v_73 = __f2;
{ let __nm_s = v_72.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_89 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_89 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C2 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_86 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_86 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_74 = __f0;
t_75 = k_strata_kernel_model_TeamId_new_a5683375(v_73);
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3385c0e::C0(__f0) => {
v_76 = __f0;
r_78 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C1(v_76)) };
}
__nm_Tstrata_types_Result_a3385c0e::C1(__f0) => {
v_77 = __f0;
r_78 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k4402d5cc();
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
v_79 = __f0;
t_80 = a0.f_0.f_5;
t_81 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_80, v_79);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
r_84 = 0u8;
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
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
__nm_trap();
}
}
}
r_89 = r_86;
}
__nm_Tstrata_types_SettingLevel::C3 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_88 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_88 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_87 = __f0;
r_88 = __nm_seq(&*{v_87.f_0}, &*{v_73});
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
if (r_89) != 0 {
t_90 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C4(v_71, v_72)) };
r_91 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_90)) };
} else {
r_91 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
}
r_107 = r_91;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_92 = __f0;
v_93 = __f1;
v_94 = __f2;
v_95 = __f3;
v_96 = __f4;
v_97 = __f5;
v_98 = __f6;
v_99 = __f7;
v_100 = __f8;
t_101 = k_strata_kernel_ledger_may_hear_33bcf88c_u(a0.f_0, a1, a3.f_3, v_93, v_94.clone(), v_95.f_0.clone());
if (t_101) != 0 {
t_102 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k59f55bd0();
t_103 = __nm_seq(&*{v_95.f_0.clone()}, &*{t_102});
if (t_103) != 0 {
r_104 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k1c8eb4a1();
} else {
r_104 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(v_95)) };
}
t_105 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C5(v_92, v_94, r_104, v_99)) };
r_106 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_105)) };
} else {
r_106 = k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8();
}
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
r_108 = r_107;
}
r_109 = r_108;
}
return r_109;
}

fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k1c8eb4a1__nm_init() -> Tstd_Option_19a690c6 {
return Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k1c8eb4a1() -> Tstd_Option_19a690c6 { __nm_konst(12900461820705513474u64, "k_strata_substrate_subscribe_notice_with_f586b1a7_u_k1c8eb4a1", k_strata_substrate_subscribe_notice_with_f586b1a7_u_k1c8eb4a1__nm_init) }

fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k4402d5cc__nm_init() -> Tstd_Option_55a4d743 {
return Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k4402d5cc() -> Tstd_Option_55a4d743 { __nm_konst(16105248040698442550u64, "k_strata_substrate_subscribe_notice_with_f586b1a7_u_k4402d5cc", k_strata_substrate_subscribe_notice_with_f586b1a7_u_k4402d5cc__nm_init) }

fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2__nm_init() -> Tstd_Option_01c4cef1 {
let mut t_0: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
t_0 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C3) };
return Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_0)) };
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2() -> Tstd_Option_01c4cef1 { __nm_konst(16652422475692913956u64, "k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2", k_strata_substrate_subscribe_notice_with_f586b1a7_u_k47f048d2__nm_init) }

fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k59f55bd0__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k59f55bd0() -> Arc<String> { __nm_konst(7262115604614332490u64, "k_strata_substrate_subscribe_notice_with_f586b1a7_u_k59f55bd0", k_strata_substrate_subscribe_notice_with_f586b1a7_u_k59f55bd0__nm_init) }

fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8__nm_init() -> Tstd_Option_01c4cef1 {
return Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8() -> Tstd_Option_01c4cef1 { __nm_konst(5773824244669646621u64, "k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8", k_strata_substrate_subscribe_notice_with_f586b1a7_u_k7c8944f8__nm_init) }

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_0(mut cp_1: Tstrata_types_Selector, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut v_2: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_5: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut r_6: u8 = 0u8;
{ let __nm_s = cp_1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d074abfb::C0 => {
r_6 = 1u8;
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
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
let mut t_12: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_13: u8 = 0u8;
let mut v_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_15: u8 = 0u8;
t_12 = k_strata_kernel_read_visible_in_a16c2a52_u(cp_9, cp_10, a0, cp_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_13 = __f0;
r_15 = v_13;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_14 = __f0;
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

fn k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7__nm_init() -> Tstd_Option_01c4cef1 {
return Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7() -> Tstd_Option_01c4cef1 { __nm_konst(5777987723601389166u64, "k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7", k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7__nm_init) }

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
let mut v_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut v_15: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_18: Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>);
let mut r_19: u8 = 0u8;
let mut v_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_21: u8 = 0u8;
let mut v_22: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut r_23: u8 = 0u8;
let mut v_24: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut r_28: u8 = 0u8;
let mut t_30: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_33: u8 = 0u8;
let mut t_34: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_36: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_37: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_38: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_39: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_40: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_41: u8 = 0u8;
let mut t_42: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_43: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_44: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_46: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_47: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_50: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_53: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_54: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_55: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_56: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_57: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_58: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
{ let __nm_s = cp_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_58 = k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_6 = __f0;
t_8 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0, v_6.f_0.clone());
t_9 = ((t_8) ^ (1u8));
t_10 = a0.f_4.f_0.clone();
t_11 = k_strata_types_SegmentId_eq_70eafeff_u(cp_7.f_0.clone(), t_10);
t_12 = ((t_11) ^ (1u8));
t_13 = ((t_9) | (t_12));
if (t_13) != 0 {
r_57 = k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7();
} else {
{ let __nm_s = cp_14.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_349df6dc::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_349df6dc::C1(__f0) => {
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
{ let __nm_s = cp_14.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c8025b52::C0 => {
{ let __nm_s = cp_14.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_21 = 1u8;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_20 = __f0;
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
v_22 = __f0;
r_23 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
{ let __nm_s = cp_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d074abfb::C0 => {
r_28 = 1u8;
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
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
t_30 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_6.clone(), cp_29.clone(), cp_7.clone());
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_31 = __f0;
r_33 = 1u8;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_32 = __f0;
r_33 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_33) != 0 {
t_34 = Tstrata_kernel_rules_Lookup { f_0: v_6.clone(), f_1: cp_5.f_2.clone() };
t_35 = a0.f_4.f_1.clone();
t_36 = k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(t_34, cp_7.clone(), t_35);
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_37 = __f0;
{ let __nm_s = v_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_50 = k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_38 = __f0;
t_39 = Tstrata_kernel_rules_Lookup { f_0: v_6, f_1: cp_5.f_2 };
t_40 = k_strata_kernel_segments_member_visible_1e130fae_u(t_39, cp_29, cp_7, v_38, a0.f_1);
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_41 = __f0;
if (v_41) != 0 {
t_42 = a0.f_4.f_0.clone();
t_43 = a0.f_4.f_1.clone();
t_44 = a0.f_4.f_2;
t_46 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C6(t_42, t_43, t_44, cp_45)) };
r_47 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_46)) };
} else {
r_47 = k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7();
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_48 = __f0;
r_49 = k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7();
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
v_51 = __f0;
r_52 = k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7();
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7();
}
r_54 = r_53;
} else {
r_54 = k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7();
}
r_55 = r_54;
} else {
r_55 = k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7();
}
r_56 = r_55;
} else {
r_56 = k_strata_substrate_subscribe_segment_notic_80936d0c_kb66e93f7();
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
let mut v_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut v_7: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>);
let mut r_11: u8 = 0u8;
let mut v_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut v_14: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut r_15: u8 = 0u8;
let mut v_16: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut r_20: u8 = 0u8;
let mut t_21: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: u8 = 0u8;
let mut t_25: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_27: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_28: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_29: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_30: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_31: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_32: u8 = 0u8;
let mut t_33: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_35: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_36: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_37: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_38: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_39: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_40: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_43: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_44: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_45: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_46: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_47: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_48: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_48 = k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_types_TenantId_eq_dc38ce95_u(a5.f_0, v_0.f_0.clone());
t_2 = ((t_1) ^ (1u8));
t_3 = a5.f_4.f_0.clone();
t_4 = k_strata_types_SegmentId_eq_70eafeff_u(a3.f_0.clone(), t_3);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_2) | (t_5));
if (t_6) != 0 {
r_47 = k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6();
} else {
{ let __nm_s = a2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_349df6dc::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_349df6dc::C1(__f0) => {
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
{ let __nm_s = a2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c8025b52::C0 => {
{ let __nm_s = a2.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_13 = 1u8;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_12 = __f0;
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
v_14 = __f0;
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
{ let __nm_s = a2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d074abfb::C0 => {
r_20 = 1u8;
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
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
t_21 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_0.clone(), a1.clone(), a3.clone());
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_22 = __f0;
r_24 = 1u8;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_23 = __f0;
r_24 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_24) != 0 {
t_25 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
t_26 = a5.f_4.f_1.clone();
t_27 = k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(t_25, a3.clone(), t_26);
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_28 = __f0;
{ let __nm_s = v_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_40 = k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_29 = __f0;
t_30 = Tstrata_kernel_rules_Lookup { f_0: v_0, f_1: a0.f_2 };
t_31 = k_strata_kernel_segments_member_visible_1e130fae_u(t_30, a1, a3, v_29, a5.f_1);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_32 = __f0;
if (v_32) != 0 {
t_33 = a5.f_4.f_0.clone();
t_34 = a5.f_4.f_1.clone();
t_35 = a5.f_4.f_2;
t_36 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C6(t_33, t_34, t_35, a4)) };
r_37 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_36)) };
} else {
r_37 = k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6();
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_38 = __f0;
r_39 = k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6();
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
v_41 = __f0;
r_42 = k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6();
}
_ => {
__nm_trap();
}
}
}
r_43 = r_42;
} else {
r_43 = k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6();
}
r_44 = r_43;
} else {
r_44 = k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6();
}
r_45 = r_44;
} else {
r_45 = k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6();
}
r_46 = r_45;
} else {
r_46 = k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6();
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

fn k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6__nm_init() -> Tstd_Option_01c4cef1 {
return Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6() -> Tstd_Option_01c4cef1 { __nm_konst(9248156473338730169u64, "k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6", k_strata_substrate_subscribe_segment_notic_80936d0c_u_k17bef0c6__nm_init) }

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_u_l_17(mut cp_18: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_18);
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_u_l_8(mut cp_9: Tstrata_types_SegmentId, mut a0: Tstrata_types_SegmentId) -> u8 {
return k_strata_types_SegmentId_eq_70eafeff_u(a0, cp_9);
}

