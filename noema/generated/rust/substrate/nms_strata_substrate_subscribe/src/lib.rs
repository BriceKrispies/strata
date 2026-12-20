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
pub fn __nm_zero() -> Self { Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C0(Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, Tstrata_types_RecordId { f_0: 0u64 }, 0u64)) } }
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u(mut a0: Tstrata_types_Selector, mut a1: Tstrata_types_DomainEvent) -> u8 {
let mut t_0: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut t_1: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_7: Arc<dyn Fn(Tstrata_types_EventKind) -> u8> = (Arc::new(|_p0: Tstrata_types_EventKind| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EventKind) -> u8>);
let mut r_8: u8 = 0u8;
let mut x_9: u8 = 0u8;
let mut t_10: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut v_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut v_14: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_16: u64 = 0u64;
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_18: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_19: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_20: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_21: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_22: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_23: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut t_29: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut v_32: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_35: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_36: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_37: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut v_39: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_40: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_41: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_42: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_43: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_44: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_45: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_46: u64 = 0u64;
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut r_48: u8 = 0u8;
let mut r_49: u8 = 0u8;
let mut x_50: u8 = 0u8;
let mut t_51: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut v_52: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_53: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut v_55: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_57: u64 = 0u64;
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_59: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_60: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_61: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_62: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_63: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_64: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_65: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_66: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_67: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_68: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_69: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_70: Arc<str> = Arc::<str>::from("");
let mut v_71: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_72: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_73: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_74: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_75: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_76: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_77: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_78: u64 = 0u64;
let mut v_79: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8>);
let mut r_83: u8 = 0u8;
let mut r_84: u8 = 0u8;
let mut x_85: u8 = 0u8;
let mut r_86: u8 = 0u8;
let mut r_87: u8 = 0u8;
let mut r_88: u8 = 0u8;
let mut v_89: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut r_90: u8 = 0u8;
t_0 = a0.f_2.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_349df6dc::C0 => {
t_1 = a0.f_1.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_c8025b52::C0 => {
r_8 = 1u8;
}
__nm_Tstd_Option_c8025b52::C1(__f0) => {
v_2 = __f0.clone();
t_7 = { let __c0 = a1.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_EventKind| -> u8 { k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_EventKind) -> u8>) };
r_8 = k_std_array_any_72a71418_u(t_7, v_2);
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
t_10 = a0.f_4.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
r_49 = 1u8;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_11 = __f0.clone();
t_12 = a1.f_6.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_13 = __f0.clone();
r_48 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_48 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_48 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_19 = __f0.clone();
r_48 = 0u8;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
{ let __nm_s = v_22;
match &*__nm_s.v {
__nm_Tstd_Option_ccceeea5::C0 => {
r_31 = 0u8;
}
__nm_Tstd_Option_ccceeea5::C1(__f0) => {
v_23 = __f0.clone();
t_29 = { let __c0 = v_11; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_24(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_30 = k_std_map_values_1b29e7ac(v_23);
r_31 = k_std_array_any_2cbde623_u(t_29, t_30);
}
_ => {
__nm_trap();
}
}
}
r_48 = r_31;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_32 = __f0.clone();
r_48 = 0u8;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
r_48 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_48 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
v_42 = __f3.clone();
v_43 = __f4.clone();
v_44 = __f5.clone();
v_45 = __f6.clone();
v_46 = __f7.clone();
v_47 = __f8.clone();
r_48 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
t_51 = a0.f_3.clone();
{ let __nm_s = t_51;
match &*__nm_s.v {
__nm_Tstd_Option_e11fcfff::C0 => {
r_84 = 1u8;
}
__nm_Tstd_Option_e11fcfff::C1(__f0) => {
v_52 = __f0.clone();
t_53 = a1.f_6.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_54 = __f0.clone();
r_83 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
v_57 = __f2.clone();
r_83 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_83 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_60 = __f0.clone();
r_83 = 0u8;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
r_83 = 0u8;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_64 = __f0.clone();
r_83 = 0u8;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
r_83 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
v_70 = __f2.clone();
r_83 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
v_73 = __f2.clone();
v_74 = __f3.clone();
v_75 = __f4.clone();
v_76 = __f5.clone();
v_77 = __f6.clone();
v_78 = __f7.clone();
v_79 = __f8.clone();
t_82 = { let __c0 = v_73; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> u8 { k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_80(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> u8>) };
r_83 = k_std_array_any_21c63fe1_u(t_82, v_52);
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
if (x_9) != 0 {
if (x_50) != 0 {
if (x_85) != 0 {
r_86 = 1u8;
} else {
r_86 = 0u8;
}
r_87 = r_86;
} else {
r_87 = 0u8;
}
r_88 = r_87;
} else {
r_88 = 0u8;
}
r_90 = r_88;
}
__nm_Tstd_Option_349df6dc::C1(__f0) => {
v_89 = __f0.clone();
r_90 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_90;
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_24(mut cp_28: Arc<Vec<Arc<str>>>, mut a0: Arc<str>) -> u8 {
let mut t_27: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_27 = { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
return k_std_array_any_2cbde623_u(t_27, cp_28);
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_25(mut cp_26: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_26));
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_3(mut cp_5: Tstrata_types_EventBody, mut a0: Tstrata_types_EventKind) -> u8 {
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
t_4 = a0.f_0.clone();
t_6 = k_strata_substrate_subscribe_kind_of_e1c74888(cp_5);
return __nm_seq(&*(t_4), &*(t_6));
}

pub fn k_strata_substrate_subscribe_Selector_admi_6ca3aded_u_l_80(mut cp_81: Tstrata_types_LedgerUnit, mut a0: Tstrata_types_LedgerUnit) -> u8 {
return k_strata_types_LedgerUnit_eq_f08e7539_u(a0, cp_81);
}

pub fn k_strata_substrate_subscribe_Selector_all_ec27eda1(mut a0: u8) -> Tstrata_types_Selector {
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

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae(mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_0(mut cp_1463: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>> {
return { let __c0 = cp_1463; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_1(mut cp_1461: Tstd_Option_fc93d43d, mut cp_1462: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>> {
return { let __c0 = a0; let __c1 = cp_1461; let __c2 = cp_1462; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_117(mut a0: u8) -> u8 {
let mut t_118: Big = Big::default();
let mut t_119: Big = Big::default();
let mut t_120: u8 = 0u8;
let mut t_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: u8 = 0u8;
let mut t_124: u8 = 0u8;
let mut t_125: Big = Big::default();
let mut t_126: Big = Big::default();
let mut t_127: u8 = 0u8;
let mut t_128: Big = Big::default();
let mut t_129: Big = Big::default();
let mut t_130: u8 = 0u8;
let mut t_131: u8 = 0u8;
let mut t_132: u8 = 0u8;
let mut t_133: Big = Big::default();
let mut t_134: Big = Big::default();
let mut t_135: u8 = 0u8;
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: u8 = 0u8;
let mut t_139: u8 = 0u8;
t_118 = Big::S(48i64);
t_119 = __nm_bofu(((a0) as u128));
t_120 = __nm_ble(t_118, t_119);
t_121 = __nm_bofu(((a0) as u128));
t_122 = Big::S(57i64);
t_123 = __nm_ble(t_121, t_122);
t_124 = ((t_120) & (t_123));
t_125 = Big::S(65i64);
t_126 = __nm_bofu(((a0) as u128));
t_127 = __nm_ble(t_125, t_126);
t_128 = __nm_bofu(((a0) as u128));
t_129 = Big::S(70i64);
t_130 = __nm_ble(t_128, t_129);
t_131 = ((t_127) & (t_130));
t_132 = ((t_124) | (t_131));
t_133 = Big::S(97i64);
t_134 = __nm_bofu(((a0) as u128));
t_135 = __nm_ble(t_133, t_134);
t_136 = __nm_bofu(((a0) as u128));
t_137 = Big::S(102i64);
t_138 = __nm_ble(t_136, t_137);
t_139 = ((t_135) & (t_138));
return ((t_132) | (t_139));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_1369(mut cp_1370: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_1370));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_2(mut cp_1458: Tstd_Option_fc93d43d, mut cp_1459: Tstd_Option_fc93d43d, mut cp_1460: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395> {
return { let __c0 = cp_1458; let __c1 = a0; let __c2 = cp_1459; let __c3 = cp_1460; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Tstrata_types_Result_d86f8395 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_22(mut a0: u8) -> u8 {
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
t_23 = Big::S(48i64);
t_24 = __nm_bofu(((a0) as u128));
t_25 = __nm_ble(t_23, t_24);
t_26 = __nm_bofu(((a0) as u128));
t_27 = Big::S(57i64);
t_28 = __nm_ble(t_26, t_27);
t_29 = ((t_25) & (t_28));
t_30 = Big::S(65i64);
t_31 = __nm_bofu(((a0) as u128));
t_32 = __nm_ble(t_30, t_31);
t_33 = __nm_bofu(((a0) as u128));
t_34 = Big::S(70i64);
t_35 = __nm_ble(t_33, t_34);
t_36 = ((t_32) & (t_35));
t_37 = ((t_29) | (t_36));
t_38 = Big::S(97i64);
t_39 = __nm_bofu(((a0) as u128));
t_40 = __nm_ble(t_38, t_39);
t_41 = __nm_bofu(((a0) as u128));
t_42 = Big::S(102i64);
t_43 = __nm_ble(t_41, t_42);
t_44 = ((t_40) & (t_43));
return ((t_37) | (t_44));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3(mut cp_4: Tstd_Option_fc93d43d, mut cp_1286: Tstd_Option_fc93d43d, mut cp_1321: Tstd_Option_fc93d43d, mut cp_1352: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395 {
let mut t_5: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut v_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut t_12: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut v_17: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_45: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_46: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_47: u8 = 0u8;
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: u64 = 0u64;
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: u64 = 0u64;
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u64 = 0u64;
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: u64 = 0u64;
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: u64 = 0u64;
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut r_86: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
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
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut t_101: u8 = 0u8;
let mut t_102: u8 = 0u8;
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: u8 = 0u8;
let mut t_106: Big = Big::default();
let mut t_107: Big = Big::default();
let mut t_108: u8 = 0u8;
let mut t_109: u8 = 0u8;
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: u8 = 0u8;
let mut t_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut t_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut t_140: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_141: Big = Big::default();
let mut t_142: Big = Big::default();
let mut t_143: Big = Big::default();
let mut t_144: u64 = 0u64;
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Big = Big::default();
let mut t_147: Big = Big::default();
let mut t_148: Big = Big::default();
let mut t_149: u64 = 0u64;
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Big = Big::default();
let mut t_153: Big = Big::default();
let mut t_154: Big = Big::default();
let mut t_155: u64 = 0u64;
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: Big = Big::default();
let mut t_161: u64 = 0u64;
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Big = Big::default();
let mut t_165: Big = Big::default();
let mut t_166: Big = Big::default();
let mut t_167: u64 = 0u64;
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_171: u8 = 0u8;
let mut t_172: Big = Big::default();
let mut t_173: Big = Big::default();
let mut t_174: Big = Big::default();
let mut t_175: u64 = 0u64;
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Big = Big::default();
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: u64 = 0u64;
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Big = Big::default();
let mut t_184: Big = Big::default();
let mut t_185: Big = Big::default();
let mut t_186: u64 = 0u64;
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Big = Big::default();
let mut t_190: Big = Big::default();
let mut t_191: Big = Big::default();
let mut t_192: u64 = 0u64;
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Big = Big::default();
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: u64 = 0u64;
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Big = Big::default();
let mut t_203: Big = Big::default();
let mut t_204: Big = Big::default();
let mut t_205: u64 = 0u64;
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: Big = Big::default();
let mut t_211: u64 = 0u64;
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Big = Big::default();
let mut t_214: Big = Big::default();
let mut t_215: Big = Big::default();
let mut t_216: u64 = 0u64;
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Big = Big::default();
let mut t_220: Big = Big::default();
let mut t_221: Big = Big::default();
let mut t_222: u64 = 0u64;
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Big = Big::default();
let mut t_226: Big = Big::default();
let mut t_227: Big = Big::default();
let mut t_228: u64 = 0u64;
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Big = Big::default();
let mut t_232: Big = Big::default();
let mut t_233: Big = Big::default();
let mut t_234: u64 = 0u64;
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Big = Big::default();
let mut t_239: Big = Big::default();
let mut t_240: Big = Big::default();
let mut t_241: u64 = 0u64;
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Big = Big::default();
let mut t_246: Big = Big::default();
let mut t_247: Big = Big::default();
let mut t_248: u64 = 0u64;
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Big = Big::default();
let mut t_251: Big = Big::default();
let mut t_252: Big = Big::default();
let mut t_253: u64 = 0u64;
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Big = Big::default();
let mut t_257: Big = Big::default();
let mut t_258: Big = Big::default();
let mut t_259: u64 = 0u64;
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Big = Big::default();
let mut t_263: Big = Big::default();
let mut t_264: Big = Big::default();
let mut t_265: u64 = 0u64;
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Big = Big::default();
let mut t_269: Big = Big::default();
let mut t_270: Big = Big::default();
let mut t_271: u64 = 0u64;
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Big = Big::default();
let mut t_276: Big = Big::default();
let mut t_277: Big = Big::default();
let mut t_278: u64 = 0u64;
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Big = Big::default();
let mut t_283: Big = Big::default();
let mut t_284: Big = Big::default();
let mut t_285: u64 = 0u64;
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Big = Big::default();
let mut t_288: Big = Big::default();
let mut t_289: Big = Big::default();
let mut t_290: u64 = 0u64;
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Big = Big::default();
let mut t_294: Big = Big::default();
let mut t_295: Big = Big::default();
let mut t_296: u64 = 0u64;
let mut t_297: Arc<str> = Arc::<str>::from("");
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Big = Big::default();
let mut t_300: Big = Big::default();
let mut t_301: Big = Big::default();
let mut t_302: u64 = 0u64;
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Big = Big::default();
let mut t_306: Big = Big::default();
let mut t_307: Big = Big::default();
let mut t_308: u64 = 0u64;
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Big = Big::default();
let mut t_313: Big = Big::default();
let mut t_314: Big = Big::default();
let mut t_315: u64 = 0u64;
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Big = Big::default();
let mut t_320: Big = Big::default();
let mut t_321: Big = Big::default();
let mut t_322: u64 = 0u64;
let mut t_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Big = Big::default();
let mut t_325: Big = Big::default();
let mut t_326: Big = Big::default();
let mut t_327: u64 = 0u64;
let mut t_328: Arc<str> = Arc::<str>::from("");
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Big = Big::default();
let mut t_331: Big = Big::default();
let mut t_332: Big = Big::default();
let mut t_333: u64 = 0u64;
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Big = Big::default();
let mut t_337: Big = Big::default();
let mut t_338: Big = Big::default();
let mut t_339: u64 = 0u64;
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut t_342: Big = Big::default();
let mut t_343: Big = Big::default();
let mut t_344: Big = Big::default();
let mut t_345: u64 = 0u64;
let mut t_346: Arc<str> = Arc::<str>::from("");
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Big = Big::default();
let mut t_350: Big = Big::default();
let mut t_351: Big = Big::default();
let mut t_352: u64 = 0u64;
let mut t_353: Arc<str> = Arc::<str>::from("");
let mut t_354: Arc<str> = Arc::<str>::from("");
let mut r_355: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_356: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_357: Big = Big::default();
let mut t_358: Big = Big::default();
let mut t_359: u8 = 0u8;
let mut t_360: Big = Big::default();
let mut t_361: Big = Big::default();
let mut t_362: u8 = 0u8;
let mut t_363: Big = Big::default();
let mut t_364: Big = Big::default();
let mut t_365: u8 = 0u8;
let mut t_366: Big = Big::default();
let mut t_367: Big = Big::default();
let mut t_368: u8 = 0u8;
let mut t_369: Big = Big::default();
let mut t_370: Big = Big::default();
let mut t_371: u8 = 0u8;
let mut t_372: u8 = 0u8;
let mut t_373: Big = Big::default();
let mut t_374: Big = Big::default();
let mut t_375: Big = Big::default();
let mut t_376: u64 = 0u64;
let mut t_377: Arc<str> = Arc::<str>::from("");
let mut t_378: Big = Big::default();
let mut t_379: Big = Big::default();
let mut t_380: u8 = 0u8;
let mut t_381: Big = Big::default();
let mut t_382: Big = Big::default();
let mut t_383: u8 = 0u8;
let mut t_384: Big = Big::default();
let mut t_385: Big = Big::default();
let mut t_386: Big = Big::default();
let mut t_387: u64 = 0u64;
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut t_389: Big = Big::default();
let mut t_390: Big = Big::default();
let mut t_391: u8 = 0u8;
let mut t_392: Big = Big::default();
let mut t_393: Big = Big::default();
let mut t_394: u8 = 0u8;
let mut t_395: u8 = 0u8;
let mut t_396: Big = Big::default();
let mut t_397: Big = Big::default();
let mut t_398: Big = Big::default();
let mut t_399: u64 = 0u64;
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Big = Big::default();
let mut t_402: Big = Big::default();
let mut t_403: u8 = 0u8;
let mut t_404: Big = Big::default();
let mut t_405: Big = Big::default();
let mut t_406: u8 = 0u8;
let mut t_407: u8 = 0u8;
let mut t_408: Big = Big::default();
let mut t_409: Big = Big::default();
let mut t_410: Big = Big::default();
let mut t_411: u64 = 0u64;
let mut t_412: Arc<str> = Arc::<str>::from("");
let mut t_413: Big = Big::default();
let mut t_414: Big = Big::default();
let mut t_415: u8 = 0u8;
let mut t_416: Big = Big::default();
let mut t_417: Big = Big::default();
let mut t_418: u8 = 0u8;
let mut t_419: u8 = 0u8;
let mut t_443: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_444: Big = Big::default();
let mut t_445: Big = Big::default();
let mut t_446: Big = Big::default();
let mut t_447: u64 = 0u64;
let mut t_448: Arc<str> = Arc::<str>::from("");
let mut t_449: Big = Big::default();
let mut t_450: Big = Big::default();
let mut t_451: Big = Big::default();
let mut t_452: u64 = 0u64;
let mut t_453: Arc<str> = Arc::<str>::from("");
let mut t_454: Big = Big::default();
let mut t_455: Big = Big::default();
let mut t_456: Big = Big::default();
let mut t_457: u64 = 0u64;
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_459: Big = Big::default();
let mut t_460: Big = Big::default();
let mut t_461: Big = Big::default();
let mut t_462: u64 = 0u64;
let mut t_463: Arc<str> = Arc::<str>::from("");
let mut t_464: Arc<str> = Arc::<str>::from("");
let mut t_465: Big = Big::default();
let mut t_466: Big = Big::default();
let mut t_467: Big = Big::default();
let mut t_468: u64 = 0u64;
let mut t_469: Arc<str> = Arc::<str>::from("");
let mut t_470: Big = Big::default();
let mut t_471: Big = Big::default();
let mut t_472: Big = Big::default();
let mut t_473: u64 = 0u64;
let mut t_474: Arc<str> = Arc::<str>::from("");
let mut t_475: Arc<str> = Arc::<str>::from("");
let mut t_476: Big = Big::default();
let mut t_477: Big = Big::default();
let mut t_478: Big = Big::default();
let mut t_479: u64 = 0u64;
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Big = Big::default();
let mut t_482: Big = Big::default();
let mut t_483: Big = Big::default();
let mut t_484: u64 = 0u64;
let mut t_485: Arc<str> = Arc::<str>::from("");
let mut t_486: Arc<str> = Arc::<str>::from("");
let mut t_487: Big = Big::default();
let mut t_488: Big = Big::default();
let mut t_489: Big = Big::default();
let mut t_490: u64 = 0u64;
let mut t_491: Arc<str> = Arc::<str>::from("");
let mut t_492: Big = Big::default();
let mut t_493: Big = Big::default();
let mut t_494: Big = Big::default();
let mut t_495: u64 = 0u64;
let mut t_496: Arc<str> = Arc::<str>::from("");
let mut t_497: Arc<str> = Arc::<str>::from("");
let mut t_498: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_499: u8 = 0u8;
let mut t_500: Big = Big::default();
let mut t_501: Big = Big::default();
let mut t_502: Big = Big::default();
let mut t_503: u64 = 0u64;
let mut t_504: Arc<str> = Arc::<str>::from("");
let mut t_505: Big = Big::default();
let mut t_506: Big = Big::default();
let mut t_507: Big = Big::default();
let mut t_508: u64 = 0u64;
let mut t_509: Arc<str> = Arc::<str>::from("");
let mut t_510: Big = Big::default();
let mut t_511: Big = Big::default();
let mut t_512: Big = Big::default();
let mut t_513: u64 = 0u64;
let mut t_514: Arc<str> = Arc::<str>::from("");
let mut t_515: Big = Big::default();
let mut t_516: Big = Big::default();
let mut t_517: Big = Big::default();
let mut t_518: u64 = 0u64;
let mut t_519: Arc<str> = Arc::<str>::from("");
let mut t_520: Arc<str> = Arc::<str>::from("");
let mut t_521: Big = Big::default();
let mut t_522: Big = Big::default();
let mut t_523: Big = Big::default();
let mut t_524: u64 = 0u64;
let mut t_525: Arc<str> = Arc::<str>::from("");
let mut t_526: Big = Big::default();
let mut t_527: Big = Big::default();
let mut t_528: Big = Big::default();
let mut t_529: u64 = 0u64;
let mut t_530: Arc<str> = Arc::<str>::from("");
let mut t_531: Arc<str> = Arc::<str>::from("");
let mut t_532: Big = Big::default();
let mut t_533: Big = Big::default();
let mut t_534: Big = Big::default();
let mut t_535: u64 = 0u64;
let mut t_536: Arc<str> = Arc::<str>::from("");
let mut t_537: Big = Big::default();
let mut t_538: Big = Big::default();
let mut t_539: Big = Big::default();
let mut t_540: u64 = 0u64;
let mut t_541: Arc<str> = Arc::<str>::from("");
let mut t_542: Arc<str> = Arc::<str>::from("");
let mut t_543: Big = Big::default();
let mut t_544: Big = Big::default();
let mut t_545: Big = Big::default();
let mut t_546: u64 = 0u64;
let mut t_547: Arc<str> = Arc::<str>::from("");
let mut t_548: Big = Big::default();
let mut t_549: Big = Big::default();
let mut t_550: Big = Big::default();
let mut t_551: u64 = 0u64;
let mut t_552: Arc<str> = Arc::<str>::from("");
let mut t_553: Arc<str> = Arc::<str>::from("");
let mut t_554: Arc<str> = Arc::<str>::from("");
let mut t_555: Big = Big::default();
let mut t_556: Big = Big::default();
let mut t_557: Big = Big::default();
let mut t_558: u64 = 0u64;
let mut t_559: Arc<str> = Arc::<str>::from("");
let mut t_560: Arc<str> = Arc::<str>::from("");
let mut t_561: Big = Big::default();
let mut t_562: Big = Big::default();
let mut t_563: Big = Big::default();
let mut t_564: u64 = 0u64;
let mut t_565: Arc<str> = Arc::<str>::from("");
let mut t_566: Big = Big::default();
let mut t_567: Big = Big::default();
let mut t_568: Big = Big::default();
let mut t_569: u64 = 0u64;
let mut t_570: Arc<str> = Arc::<str>::from("");
let mut t_571: Big = Big::default();
let mut t_572: Big = Big::default();
let mut t_573: Big = Big::default();
let mut t_574: u64 = 0u64;
let mut t_575: Arc<str> = Arc::<str>::from("");
let mut t_576: Big = Big::default();
let mut t_577: Big = Big::default();
let mut t_578: Big = Big::default();
let mut t_579: u64 = 0u64;
let mut t_580: Arc<str> = Arc::<str>::from("");
let mut t_581: Arc<str> = Arc::<str>::from("");
let mut t_582: Big = Big::default();
let mut t_583: Big = Big::default();
let mut t_584: Big = Big::default();
let mut t_585: u64 = 0u64;
let mut t_586: Arc<str> = Arc::<str>::from("");
let mut t_587: Big = Big::default();
let mut t_588: Big = Big::default();
let mut t_589: Big = Big::default();
let mut t_590: u64 = 0u64;
let mut t_591: Arc<str> = Arc::<str>::from("");
let mut t_592: Arc<str> = Arc::<str>::from("");
let mut t_593: Big = Big::default();
let mut t_594: Big = Big::default();
let mut t_595: Big = Big::default();
let mut t_596: u64 = 0u64;
let mut t_597: Arc<str> = Arc::<str>::from("");
let mut t_598: Big = Big::default();
let mut t_599: Big = Big::default();
let mut t_600: Big = Big::default();
let mut t_601: u64 = 0u64;
let mut t_602: Arc<str> = Arc::<str>::from("");
let mut t_603: Arc<str> = Arc::<str>::from("");
let mut t_604: Big = Big::default();
let mut t_605: Big = Big::default();
let mut t_606: Big = Big::default();
let mut t_607: u64 = 0u64;
let mut t_608: Arc<str> = Arc::<str>::from("");
let mut t_609: Big = Big::default();
let mut t_610: Big = Big::default();
let mut t_611: Big = Big::default();
let mut t_612: u64 = 0u64;
let mut t_613: Arc<str> = Arc::<str>::from("");
let mut t_614: Arc<str> = Arc::<str>::from("");
let mut t_615: Arc<str> = Arc::<str>::from("");
let mut t_616: Big = Big::default();
let mut t_617: Big = Big::default();
let mut t_618: Big = Big::default();
let mut t_619: u64 = 0u64;
let mut t_620: Arc<str> = Arc::<str>::from("");
let mut t_621: Arc<str> = Arc::<str>::from("");
let mut t_622: Arc<str> = Arc::<str>::from("");
let mut t_623: Big = Big::default();
let mut t_624: Big = Big::default();
let mut t_625: Big = Big::default();
let mut t_626: u64 = 0u64;
let mut t_627: Arc<str> = Arc::<str>::from("");
let mut t_628: Big = Big::default();
let mut t_629: Big = Big::default();
let mut t_630: Big = Big::default();
let mut t_631: u64 = 0u64;
let mut t_632: Arc<str> = Arc::<str>::from("");
let mut t_633: Big = Big::default();
let mut t_634: Big = Big::default();
let mut t_635: Big = Big::default();
let mut t_636: u64 = 0u64;
let mut t_637: Arc<str> = Arc::<str>::from("");
let mut t_638: Big = Big::default();
let mut t_639: Big = Big::default();
let mut t_640: Big = Big::default();
let mut t_641: u64 = 0u64;
let mut t_642: Arc<str> = Arc::<str>::from("");
let mut t_643: Arc<str> = Arc::<str>::from("");
let mut t_644: Big = Big::default();
let mut t_645: Big = Big::default();
let mut t_646: Big = Big::default();
let mut t_647: u64 = 0u64;
let mut t_648: Arc<str> = Arc::<str>::from("");
let mut t_649: Big = Big::default();
let mut t_650: Big = Big::default();
let mut t_651: Big = Big::default();
let mut t_652: u64 = 0u64;
let mut t_653: Arc<str> = Arc::<str>::from("");
let mut t_654: Arc<str> = Arc::<str>::from("");
let mut t_655: Big = Big::default();
let mut t_656: Big = Big::default();
let mut t_657: Big = Big::default();
let mut t_658: u64 = 0u64;
let mut t_659: Arc<str> = Arc::<str>::from("");
let mut t_660: Big = Big::default();
let mut t_661: Big = Big::default();
let mut t_662: Big = Big::default();
let mut t_663: u64 = 0u64;
let mut t_664: Arc<str> = Arc::<str>::from("");
let mut t_665: Arc<str> = Arc::<str>::from("");
let mut t_666: Big = Big::default();
let mut t_667: Big = Big::default();
let mut t_668: Big = Big::default();
let mut t_669: u64 = 0u64;
let mut t_670: Arc<str> = Arc::<str>::from("");
let mut t_671: Big = Big::default();
let mut t_672: Big = Big::default();
let mut t_673: Big = Big::default();
let mut t_674: u64 = 0u64;
let mut t_675: Arc<str> = Arc::<str>::from("");
let mut t_676: Arc<str> = Arc::<str>::from("");
let mut t_677: Arc<str> = Arc::<str>::from("");
let mut t_678: Big = Big::default();
let mut t_679: Big = Big::default();
let mut t_680: Big = Big::default();
let mut t_681: u64 = 0u64;
let mut t_682: Arc<str> = Arc::<str>::from("");
let mut t_683: Arc<str> = Arc::<str>::from("");
let mut t_684: Arc<str> = Arc::<str>::from("");
let mut t_685: Big = Big::default();
let mut t_686: Big = Big::default();
let mut t_687: Big = Big::default();
let mut t_688: u64 = 0u64;
let mut t_689: Arc<str> = Arc::<str>::from("");
let mut t_690: Big = Big::default();
let mut t_691: Big = Big::default();
let mut t_692: Big = Big::default();
let mut t_693: u64 = 0u64;
let mut t_694: Arc<str> = Arc::<str>::from("");
let mut t_695: Big = Big::default();
let mut t_696: Big = Big::default();
let mut t_697: Big = Big::default();
let mut t_698: u64 = 0u64;
let mut t_699: Arc<str> = Arc::<str>::from("");
let mut t_700: Big = Big::default();
let mut t_701: Big = Big::default();
let mut t_702: Big = Big::default();
let mut t_703: u64 = 0u64;
let mut t_704: Arc<str> = Arc::<str>::from("");
let mut t_705: Arc<str> = Arc::<str>::from("");
let mut t_706: Big = Big::default();
let mut t_707: Big = Big::default();
let mut t_708: Big = Big::default();
let mut t_709: u64 = 0u64;
let mut t_710: Arc<str> = Arc::<str>::from("");
let mut t_711: Big = Big::default();
let mut t_712: Big = Big::default();
let mut t_713: Big = Big::default();
let mut t_714: u64 = 0u64;
let mut t_715: Arc<str> = Arc::<str>::from("");
let mut t_716: Arc<str> = Arc::<str>::from("");
let mut t_717: Big = Big::default();
let mut t_718: Big = Big::default();
let mut t_719: Big = Big::default();
let mut t_720: u64 = 0u64;
let mut t_721: Arc<str> = Arc::<str>::from("");
let mut t_722: Big = Big::default();
let mut t_723: Big = Big::default();
let mut t_724: Big = Big::default();
let mut t_725: u64 = 0u64;
let mut t_726: Arc<str> = Arc::<str>::from("");
let mut t_727: Arc<str> = Arc::<str>::from("");
let mut t_728: Big = Big::default();
let mut t_729: Big = Big::default();
let mut t_730: Big = Big::default();
let mut t_731: u64 = 0u64;
let mut t_732: Arc<str> = Arc::<str>::from("");
let mut t_733: Big = Big::default();
let mut t_734: Big = Big::default();
let mut t_735: Big = Big::default();
let mut t_736: u64 = 0u64;
let mut t_737: Arc<str> = Arc::<str>::from("");
let mut t_738: Arc<str> = Arc::<str>::from("");
let mut t_739: Arc<str> = Arc::<str>::from("");
let mut t_740: Big = Big::default();
let mut t_741: Big = Big::default();
let mut t_742: Big = Big::default();
let mut t_743: u64 = 0u64;
let mut t_744: Arc<str> = Arc::<str>::from("");
let mut t_745: Arc<str> = Arc::<str>::from("");
let mut t_746: Arc<str> = Arc::<str>::from("");
let mut t_747: Big = Big::default();
let mut t_748: Big = Big::default();
let mut t_749: Big = Big::default();
let mut t_750: u64 = 0u64;
let mut t_751: Arc<str> = Arc::<str>::from("");
let mut t_752: Big = Big::default();
let mut t_753: Big = Big::default();
let mut t_754: Big = Big::default();
let mut t_755: u64 = 0u64;
let mut t_756: Arc<str> = Arc::<str>::from("");
let mut t_757: Big = Big::default();
let mut t_758: Big = Big::default();
let mut t_759: Big = Big::default();
let mut t_760: u64 = 0u64;
let mut t_761: Arc<str> = Arc::<str>::from("");
let mut t_762: Big = Big::default();
let mut t_763: Big = Big::default();
let mut t_764: Big = Big::default();
let mut t_765: u64 = 0u64;
let mut t_766: Arc<str> = Arc::<str>::from("");
let mut t_767: Arc<str> = Arc::<str>::from("");
let mut t_768: Big = Big::default();
let mut t_769: Big = Big::default();
let mut t_770: Big = Big::default();
let mut t_771: u64 = 0u64;
let mut t_772: Arc<str> = Arc::<str>::from("");
let mut t_773: Big = Big::default();
let mut t_774: Big = Big::default();
let mut t_775: Big = Big::default();
let mut t_776: u64 = 0u64;
let mut t_777: Arc<str> = Arc::<str>::from("");
let mut t_778: Arc<str> = Arc::<str>::from("");
let mut t_779: Big = Big::default();
let mut t_780: Big = Big::default();
let mut t_781: Big = Big::default();
let mut t_782: u64 = 0u64;
let mut t_783: Arc<str> = Arc::<str>::from("");
let mut t_784: Big = Big::default();
let mut t_785: Big = Big::default();
let mut t_786: Big = Big::default();
let mut t_787: u64 = 0u64;
let mut t_788: Arc<str> = Arc::<str>::from("");
let mut t_789: Arc<str> = Arc::<str>::from("");
let mut t_790: Big = Big::default();
let mut t_791: Big = Big::default();
let mut t_792: Big = Big::default();
let mut t_793: u64 = 0u64;
let mut t_794: Arc<str> = Arc::<str>::from("");
let mut t_795: Big = Big::default();
let mut t_796: Big = Big::default();
let mut t_797: Big = Big::default();
let mut t_798: u64 = 0u64;
let mut t_799: Arc<str> = Arc::<str>::from("");
let mut t_800: Arc<str> = Arc::<str>::from("");
let mut t_801: Arc<str> = Arc::<str>::from("");
let mut t_802: Big = Big::default();
let mut t_803: Big = Big::default();
let mut t_804: Big = Big::default();
let mut t_805: u64 = 0u64;
let mut t_806: Arc<str> = Arc::<str>::from("");
let mut t_807: Arc<str> = Arc::<str>::from("");
let mut r_808: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_809: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_810: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_811: Big = Big::default();
let mut t_812: Big = Big::default();
let mut t_813: u8 = 0u8;
let mut t_814: Big = Big::default();
let mut t_815: Big = Big::default();
let mut t_816: Big = Big::default();
let mut t_817: u64 = 0u64;
let mut t_818: Arc<str> = Arc::<str>::from("");
let mut t_819: Arc<str> = Arc::<str>::from("");
let mut t_820: u8 = 0u8;
let mut t_821: Big = Big::default();
let mut t_822: Big = Big::default();
let mut t_823: Big = Big::default();
let mut t_824: u64 = 0u64;
let mut t_825: Arc<str> = Arc::<str>::from("");
let mut t_826: Big = Big::default();
let mut t_827: Big = Big::default();
let mut t_828: u8 = 0u8;
let mut t_829: Big = Big::default();
let mut t_830: Big = Big::default();
let mut t_831: u8 = 0u8;
let mut t_832: Big = Big::default();
let mut t_833: Big = Big::default();
let mut t_834: Big = Big::default();
let mut t_835: u64 = 0u64;
let mut t_836: Arc<str> = Arc::<str>::from("");
let mut t_837: Big = Big::default();
let mut t_838: Big = Big::default();
let mut t_839: u8 = 0u8;
let mut t_840: Big = Big::default();
let mut t_841: Big = Big::default();
let mut t_842: u8 = 0u8;
let mut t_843: u8 = 0u8;
let mut t_844: Big = Big::default();
let mut t_845: Big = Big::default();
let mut t_846: Big = Big::default();
let mut t_847: u64 = 0u64;
let mut t_848: Arc<str> = Arc::<str>::from("");
let mut t_849: Big = Big::default();
let mut t_850: Big = Big::default();
let mut t_851: u8 = 0u8;
let mut t_852: Big = Big::default();
let mut t_853: Big = Big::default();
let mut t_854: u8 = 0u8;
let mut t_855: u8 = 0u8;
let mut t_856: Big = Big::default();
let mut t_857: Big = Big::default();
let mut t_858: Big = Big::default();
let mut t_859: u64 = 0u64;
let mut t_860: Arc<str> = Arc::<str>::from("");
let mut t_861: Big = Big::default();
let mut t_862: Big = Big::default();
let mut t_863: u8 = 0u8;
let mut t_864: Big = Big::default();
let mut t_865: Big = Big::default();
let mut t_866: u8 = 0u8;
let mut t_867: u8 = 0u8;
let mut t_891: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_892: Big = Big::default();
let mut t_893: Big = Big::default();
let mut t_894: Big = Big::default();
let mut t_895: u64 = 0u64;
let mut t_896: Arc<str> = Arc::<str>::from("");
let mut t_897: Big = Big::default();
let mut t_898: Big = Big::default();
let mut t_899: Big = Big::default();
let mut t_900: u64 = 0u64;
let mut t_901: Arc<str> = Arc::<str>::from("");
let mut t_902: Big = Big::default();
let mut t_903: Big = Big::default();
let mut t_904: Big = Big::default();
let mut t_905: u64 = 0u64;
let mut t_906: Arc<str> = Arc::<str>::from("");
let mut t_907: Big = Big::default();
let mut t_908: Big = Big::default();
let mut t_909: Big = Big::default();
let mut t_910: u64 = 0u64;
let mut t_911: Arc<str> = Arc::<str>::from("");
let mut t_912: Arc<str> = Arc::<str>::from("");
let mut t_913: Big = Big::default();
let mut t_914: Big = Big::default();
let mut t_915: Big = Big::default();
let mut t_916: u64 = 0u64;
let mut t_917: Arc<str> = Arc::<str>::from("");
let mut t_918: Big = Big::default();
let mut t_919: Big = Big::default();
let mut t_920: Big = Big::default();
let mut t_921: u64 = 0u64;
let mut t_922: Arc<str> = Arc::<str>::from("");
let mut t_923: Arc<str> = Arc::<str>::from("");
let mut t_924: Big = Big::default();
let mut t_925: Big = Big::default();
let mut t_926: Big = Big::default();
let mut t_927: u64 = 0u64;
let mut t_928: Arc<str> = Arc::<str>::from("");
let mut t_929: Big = Big::default();
let mut t_930: Big = Big::default();
let mut t_931: Big = Big::default();
let mut t_932: u64 = 0u64;
let mut t_933: Arc<str> = Arc::<str>::from("");
let mut t_934: Arc<str> = Arc::<str>::from("");
let mut t_935: Big = Big::default();
let mut t_936: Big = Big::default();
let mut t_937: Big = Big::default();
let mut t_938: u64 = 0u64;
let mut t_939: Arc<str> = Arc::<str>::from("");
let mut t_940: Big = Big::default();
let mut t_941: Big = Big::default();
let mut t_942: Big = Big::default();
let mut t_943: u64 = 0u64;
let mut t_944: Arc<str> = Arc::<str>::from("");
let mut t_945: Arc<str> = Arc::<str>::from("");
let mut t_946: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_947: u8 = 0u8;
let mut t_948: Big = Big::default();
let mut t_949: Big = Big::default();
let mut t_950: Big = Big::default();
let mut t_951: u64 = 0u64;
let mut t_952: Arc<str> = Arc::<str>::from("");
let mut t_953: Big = Big::default();
let mut t_954: Big = Big::default();
let mut t_955: Big = Big::default();
let mut t_956: u64 = 0u64;
let mut t_957: Arc<str> = Arc::<str>::from("");
let mut t_958: Big = Big::default();
let mut t_959: Big = Big::default();
let mut t_960: Big = Big::default();
let mut t_961: u64 = 0u64;
let mut t_962: Arc<str> = Arc::<str>::from("");
let mut t_963: Big = Big::default();
let mut t_964: Big = Big::default();
let mut t_965: Big = Big::default();
let mut t_966: u64 = 0u64;
let mut t_967: Arc<str> = Arc::<str>::from("");
let mut t_968: Arc<str> = Arc::<str>::from("");
let mut t_969: Big = Big::default();
let mut t_970: Big = Big::default();
let mut t_971: Big = Big::default();
let mut t_972: u64 = 0u64;
let mut t_973: Arc<str> = Arc::<str>::from("");
let mut t_974: Big = Big::default();
let mut t_975: Big = Big::default();
let mut t_976: Big = Big::default();
let mut t_977: u64 = 0u64;
let mut t_978: Arc<str> = Arc::<str>::from("");
let mut t_979: Arc<str> = Arc::<str>::from("");
let mut t_980: Big = Big::default();
let mut t_981: Big = Big::default();
let mut t_982: Big = Big::default();
let mut t_983: u64 = 0u64;
let mut t_984: Arc<str> = Arc::<str>::from("");
let mut t_985: Big = Big::default();
let mut t_986: Big = Big::default();
let mut t_987: Big = Big::default();
let mut t_988: u64 = 0u64;
let mut t_989: Arc<str> = Arc::<str>::from("");
let mut t_990: Arc<str> = Arc::<str>::from("");
let mut t_991: Big = Big::default();
let mut t_992: Big = Big::default();
let mut t_993: Big = Big::default();
let mut t_994: u64 = 0u64;
let mut t_995: Arc<str> = Arc::<str>::from("");
let mut t_996: Big = Big::default();
let mut t_997: Big = Big::default();
let mut t_998: Big = Big::default();
let mut t_999: u64 = 0u64;
let mut t_1000: Arc<str> = Arc::<str>::from("");
let mut t_1001: Arc<str> = Arc::<str>::from("");
let mut t_1002: Arc<str> = Arc::<str>::from("");
let mut t_1003: Big = Big::default();
let mut t_1004: Big = Big::default();
let mut t_1005: Big = Big::default();
let mut t_1006: u64 = 0u64;
let mut t_1007: Arc<str> = Arc::<str>::from("");
let mut t_1008: Arc<str> = Arc::<str>::from("");
let mut t_1009: Big = Big::default();
let mut t_1010: Big = Big::default();
let mut t_1011: Big = Big::default();
let mut t_1012: u64 = 0u64;
let mut t_1013: Arc<str> = Arc::<str>::from("");
let mut t_1014: Big = Big::default();
let mut t_1015: Big = Big::default();
let mut t_1016: Big = Big::default();
let mut t_1017: u64 = 0u64;
let mut t_1018: Arc<str> = Arc::<str>::from("");
let mut t_1019: Big = Big::default();
let mut t_1020: Big = Big::default();
let mut t_1021: Big = Big::default();
let mut t_1022: u64 = 0u64;
let mut t_1023: Arc<str> = Arc::<str>::from("");
let mut t_1024: Big = Big::default();
let mut t_1025: Big = Big::default();
let mut t_1026: Big = Big::default();
let mut t_1027: u64 = 0u64;
let mut t_1028: Arc<str> = Arc::<str>::from("");
let mut t_1029: Arc<str> = Arc::<str>::from("");
let mut t_1030: Big = Big::default();
let mut t_1031: Big = Big::default();
let mut t_1032: Big = Big::default();
let mut t_1033: u64 = 0u64;
let mut t_1034: Arc<str> = Arc::<str>::from("");
let mut t_1035: Big = Big::default();
let mut t_1036: Big = Big::default();
let mut t_1037: Big = Big::default();
let mut t_1038: u64 = 0u64;
let mut t_1039: Arc<str> = Arc::<str>::from("");
let mut t_1040: Arc<str> = Arc::<str>::from("");
let mut t_1041: Big = Big::default();
let mut t_1042: Big = Big::default();
let mut t_1043: Big = Big::default();
let mut t_1044: u64 = 0u64;
let mut t_1045: Arc<str> = Arc::<str>::from("");
let mut t_1046: Big = Big::default();
let mut t_1047: Big = Big::default();
let mut t_1048: Big = Big::default();
let mut t_1049: u64 = 0u64;
let mut t_1050: Arc<str> = Arc::<str>::from("");
let mut t_1051: Arc<str> = Arc::<str>::from("");
let mut t_1052: Big = Big::default();
let mut t_1053: Big = Big::default();
let mut t_1054: Big = Big::default();
let mut t_1055: u64 = 0u64;
let mut t_1056: Arc<str> = Arc::<str>::from("");
let mut t_1057: Big = Big::default();
let mut t_1058: Big = Big::default();
let mut t_1059: Big = Big::default();
let mut t_1060: u64 = 0u64;
let mut t_1061: Arc<str> = Arc::<str>::from("");
let mut t_1062: Arc<str> = Arc::<str>::from("");
let mut t_1063: Arc<str> = Arc::<str>::from("");
let mut t_1064: Big = Big::default();
let mut t_1065: Big = Big::default();
let mut t_1066: Big = Big::default();
let mut t_1067: u64 = 0u64;
let mut t_1068: Arc<str> = Arc::<str>::from("");
let mut t_1069: Arc<str> = Arc::<str>::from("");
let mut t_1070: Arc<str> = Arc::<str>::from("");
let mut t_1071: Big = Big::default();
let mut t_1072: Big = Big::default();
let mut t_1073: Big = Big::default();
let mut t_1074: u64 = 0u64;
let mut t_1075: Arc<str> = Arc::<str>::from("");
let mut t_1076: Big = Big::default();
let mut t_1077: Big = Big::default();
let mut t_1078: Big = Big::default();
let mut t_1079: u64 = 0u64;
let mut t_1080: Arc<str> = Arc::<str>::from("");
let mut t_1081: Big = Big::default();
let mut t_1082: Big = Big::default();
let mut t_1083: Big = Big::default();
let mut t_1084: u64 = 0u64;
let mut t_1085: Arc<str> = Arc::<str>::from("");
let mut t_1086: Big = Big::default();
let mut t_1087: Big = Big::default();
let mut t_1088: Big = Big::default();
let mut t_1089: u64 = 0u64;
let mut t_1090: Arc<str> = Arc::<str>::from("");
let mut t_1091: Arc<str> = Arc::<str>::from("");
let mut t_1092: Big = Big::default();
let mut t_1093: Big = Big::default();
let mut t_1094: Big = Big::default();
let mut t_1095: u64 = 0u64;
let mut t_1096: Arc<str> = Arc::<str>::from("");
let mut t_1097: Big = Big::default();
let mut t_1098: Big = Big::default();
let mut t_1099: Big = Big::default();
let mut t_1100: u64 = 0u64;
let mut t_1101: Arc<str> = Arc::<str>::from("");
let mut t_1102: Arc<str> = Arc::<str>::from("");
let mut t_1103: Big = Big::default();
let mut t_1104: Big = Big::default();
let mut t_1105: Big = Big::default();
let mut t_1106: u64 = 0u64;
let mut t_1107: Arc<str> = Arc::<str>::from("");
let mut t_1108: Big = Big::default();
let mut t_1109: Big = Big::default();
let mut t_1110: Big = Big::default();
let mut t_1111: u64 = 0u64;
let mut t_1112: Arc<str> = Arc::<str>::from("");
let mut t_1113: Arc<str> = Arc::<str>::from("");
let mut t_1114: Big = Big::default();
let mut t_1115: Big = Big::default();
let mut t_1116: Big = Big::default();
let mut t_1117: u64 = 0u64;
let mut t_1118: Arc<str> = Arc::<str>::from("");
let mut t_1119: Big = Big::default();
let mut t_1120: Big = Big::default();
let mut t_1121: Big = Big::default();
let mut t_1122: u64 = 0u64;
let mut t_1123: Arc<str> = Arc::<str>::from("");
let mut t_1124: Arc<str> = Arc::<str>::from("");
let mut t_1125: Arc<str> = Arc::<str>::from("");
let mut t_1126: Big = Big::default();
let mut t_1127: Big = Big::default();
let mut t_1128: Big = Big::default();
let mut t_1129: u64 = 0u64;
let mut t_1130: Arc<str> = Arc::<str>::from("");
let mut t_1131: Arc<str> = Arc::<str>::from("");
let mut t_1132: Arc<str> = Arc::<str>::from("");
let mut t_1133: Big = Big::default();
let mut t_1134: Big = Big::default();
let mut t_1135: Big = Big::default();
let mut t_1136: u64 = 0u64;
let mut t_1137: Arc<str> = Arc::<str>::from("");
let mut t_1138: Big = Big::default();
let mut t_1139: Big = Big::default();
let mut t_1140: Big = Big::default();
let mut t_1141: u64 = 0u64;
let mut t_1142: Arc<str> = Arc::<str>::from("");
let mut t_1143: Big = Big::default();
let mut t_1144: Big = Big::default();
let mut t_1145: Big = Big::default();
let mut t_1146: u64 = 0u64;
let mut t_1147: Arc<str> = Arc::<str>::from("");
let mut t_1148: Big = Big::default();
let mut t_1149: Big = Big::default();
let mut t_1150: Big = Big::default();
let mut t_1151: u64 = 0u64;
let mut t_1152: Arc<str> = Arc::<str>::from("");
let mut t_1153: Arc<str> = Arc::<str>::from("");
let mut t_1154: Big = Big::default();
let mut t_1155: Big = Big::default();
let mut t_1156: Big = Big::default();
let mut t_1157: u64 = 0u64;
let mut t_1158: Arc<str> = Arc::<str>::from("");
let mut t_1159: Big = Big::default();
let mut t_1160: Big = Big::default();
let mut t_1161: Big = Big::default();
let mut t_1162: u64 = 0u64;
let mut t_1163: Arc<str> = Arc::<str>::from("");
let mut t_1164: Arc<str> = Arc::<str>::from("");
let mut t_1165: Big = Big::default();
let mut t_1166: Big = Big::default();
let mut t_1167: Big = Big::default();
let mut t_1168: u64 = 0u64;
let mut t_1169: Arc<str> = Arc::<str>::from("");
let mut t_1170: Big = Big::default();
let mut t_1171: Big = Big::default();
let mut t_1172: Big = Big::default();
let mut t_1173: u64 = 0u64;
let mut t_1174: Arc<str> = Arc::<str>::from("");
let mut t_1175: Arc<str> = Arc::<str>::from("");
let mut t_1176: Big = Big::default();
let mut t_1177: Big = Big::default();
let mut t_1178: Big = Big::default();
let mut t_1179: u64 = 0u64;
let mut t_1180: Arc<str> = Arc::<str>::from("");
let mut t_1181: Big = Big::default();
let mut t_1182: Big = Big::default();
let mut t_1183: Big = Big::default();
let mut t_1184: u64 = 0u64;
let mut t_1185: Arc<str> = Arc::<str>::from("");
let mut t_1186: Arc<str> = Arc::<str>::from("");
let mut t_1187: Arc<str> = Arc::<str>::from("");
let mut t_1188: Big = Big::default();
let mut t_1189: Big = Big::default();
let mut t_1190: Big = Big::default();
let mut t_1191: u64 = 0u64;
let mut t_1192: Arc<str> = Arc::<str>::from("");
let mut t_1193: Arc<str> = Arc::<str>::from("");
let mut t_1194: Arc<str> = Arc::<str>::from("");
let mut t_1195: Big = Big::default();
let mut t_1196: Big = Big::default();
let mut t_1197: Big = Big::default();
let mut t_1198: u64 = 0u64;
let mut t_1199: Arc<str> = Arc::<str>::from("");
let mut t_1200: Big = Big::default();
let mut t_1201: Big = Big::default();
let mut t_1202: Big = Big::default();
let mut t_1203: u64 = 0u64;
let mut t_1204: Arc<str> = Arc::<str>::from("");
let mut t_1205: Big = Big::default();
let mut t_1206: Big = Big::default();
let mut t_1207: Big = Big::default();
let mut t_1208: u64 = 0u64;
let mut t_1209: Arc<str> = Arc::<str>::from("");
let mut t_1210: Big = Big::default();
let mut t_1211: Big = Big::default();
let mut t_1212: Big = Big::default();
let mut t_1213: u64 = 0u64;
let mut t_1214: Arc<str> = Arc::<str>::from("");
let mut t_1215: Arc<str> = Arc::<str>::from("");
let mut t_1216: Big = Big::default();
let mut t_1217: Big = Big::default();
let mut t_1218: Big = Big::default();
let mut t_1219: u64 = 0u64;
let mut t_1220: Arc<str> = Arc::<str>::from("");
let mut t_1221: Big = Big::default();
let mut t_1222: Big = Big::default();
let mut t_1223: Big = Big::default();
let mut t_1224: u64 = 0u64;
let mut t_1225: Arc<str> = Arc::<str>::from("");
let mut t_1226: Arc<str> = Arc::<str>::from("");
let mut t_1227: Big = Big::default();
let mut t_1228: Big = Big::default();
let mut t_1229: Big = Big::default();
let mut t_1230: u64 = 0u64;
let mut t_1231: Arc<str> = Arc::<str>::from("");
let mut t_1232: Big = Big::default();
let mut t_1233: Big = Big::default();
let mut t_1234: Big = Big::default();
let mut t_1235: u64 = 0u64;
let mut t_1236: Arc<str> = Arc::<str>::from("");
let mut t_1237: Arc<str> = Arc::<str>::from("");
let mut t_1238: Big = Big::default();
let mut t_1239: Big = Big::default();
let mut t_1240: Big = Big::default();
let mut t_1241: u64 = 0u64;
let mut t_1242: Arc<str> = Arc::<str>::from("");
let mut t_1243: Big = Big::default();
let mut t_1244: Big = Big::default();
let mut t_1245: Big = Big::default();
let mut t_1246: u64 = 0u64;
let mut t_1247: Arc<str> = Arc::<str>::from("");
let mut t_1248: Arc<str> = Arc::<str>::from("");
let mut t_1249: Arc<str> = Arc::<str>::from("");
let mut t_1250: Big = Big::default();
let mut t_1251: Big = Big::default();
let mut t_1252: Big = Big::default();
let mut t_1253: u64 = 0u64;
let mut t_1254: Arc<str> = Arc::<str>::from("");
let mut t_1255: Arc<str> = Arc::<str>::from("");
let mut r_1256: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1257: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1258: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1259: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1260: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1261: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1262: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1263: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1264: Arc<str> = Arc::<str>::from("");
let mut t_1265: Arc<str> = Arc::<str>::from("");
let mut v_1266: Arc<str> = Arc::<str>::from("");
let mut t_1267: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1268: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_1269: Tstrata_types_Result_d3421c51 = Tstrata_types_Result_d3421c51::__nm_zero();
let mut v_1270: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_1271: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut v_1272: Arc<str> = Arc::<str>::from("");
let mut r_1273: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut v_1274: Arc<str> = Arc::<str>::from("");
let mut r_1275: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut v_1276: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_1277: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_1278: Tstd_Set_0b61d4a8 = Tstd_Set_0b61d4a8::__nm_zero();
let mut t_1279: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_1280: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut v_1281: Arc<str> = Arc::<str>::from("");
let mut r_1282: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut r_1283: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut r_1284: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut v_1285: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut t_1287: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut v_1288: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1289: Big = Big::default();
let mut t_1290: Big = Big::default();
let mut t_1291: u8 = 0u8;
let mut t_1292: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1293: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut t_1294: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut t_1295: Arc<str> = Arc::<str>::from("");
let mut t_1296: u64 = 0u64;
let mut t_1297: u64 = 0u64;
let mut v_1299: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1300: Tstrata_types_Result_46ef12a2 = Tstrata_types_Result_46ef12a2::__nm_zero();
let mut v_1301: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_1302: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1303: Arc<str> = Arc::<str>::from("");
let mut r_1304: Tstrata_types_Result_142d2a70 = Tstrata_types_Result_142d2a70::__nm_zero();
let mut v_1305: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1306: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut v_1307: Arc<str> = Arc::<str>::from("");
let mut r_1308: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut v_1309: Arc<str> = Arc::<str>::from("");
let mut r_1310: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut v_1311: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1312: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_1313: Tstd_Set_518d1d98 = Tstd_Set_518d1d98::__nm_zero();
let mut t_1314: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1315: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut v_1316: Arc<str> = Arc::<str>::from("");
let mut r_1317: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut r_1318: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut r_1319: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut v_1320: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut t_1322: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_1323: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1324: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1325: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut t_1326: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut t_1327: Arc<str> = Arc::<str>::from("");
let mut t_1328: u64 = 0u64;
let mut t_1329: u64 = 0u64;
let mut v_1331: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1332: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_1333: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1334: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1335: Arc<str> = Arc::<str>::from("");
let mut r_1336: Tstrata_types_Result_b458f903 = Tstrata_types_Result_b458f903::__nm_zero();
let mut v_1337: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1338: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_1339: Arc<str> = Arc::<str>::from("");
let mut r_1340: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut v_1341: Arc<str> = Arc::<str>::from("");
let mut r_1342: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut v_1343: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1344: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1345: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_1346: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1347: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_1348: Arc<str> = Arc::<str>::from("");
let mut r_1349: Tstrata_types_Result_b7cb754b = Tstrata_types_Result_b7cb754b::__nm_zero();
let mut r_1350: Tstrata_types_Result_b7cb754b = Tstrata_types_Result_b7cb754b::__nm_zero();
let mut v_1351: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut t_1353: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut v_1354: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1355: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1356: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut t_1357: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut t_1358: Arc<str> = Arc::<str>::from("");
let mut t_1359: u64 = 0u64;
let mut t_1360: u64 = 0u64;
let mut v_1362: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1363: Tstrata_types_Result_e73f096c = Tstrata_types_Result_e73f096c::__nm_zero();
let mut v_1364: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_1365: u8 = 0u8;
let mut t_1366: Arc<str> = Arc::<str>::from("");
let mut t_1367: Arc<str> = Arc::<str>::from("");
let mut t_1368: Arc<str> = Arc::<str>::from("");
let mut t_1371: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_1372: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1373: u8 = 0u8;
let mut t_1374: Arc<str> = Arc::<str>::from("");
let mut t_1375: Arc<str> = Arc::<str>::from("");
let mut t_1376: Arc<str> = Arc::<str>::from("");
let mut t_1377: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1378: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1379: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1380: Arc<str> = Arc::<str>::from("");
let mut t_1381: u64 = 0u64;
let mut t_1382: u64 = 0u64;
let mut v_1384: Arc<str> = Arc::<str>::from("");
let mut t_1385: Arc<str> = Arc::<str>::from("");
let mut t_1386: Arc<str> = Arc::<str>::from("");
let mut r_1387: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1388: Arc<str> = Arc::<str>::from("");
let mut r_1389: Arc<str> = Arc::<str>::from("");
let mut t_1390: Arc<str> = Arc::<str>::from("");
let mut r_1391: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut r_1392: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut v_1393: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1394: Arc<str> = Arc::<str>::from("");
let mut t_1395: Arc<str> = Arc::<str>::from("");
let mut t_1396: Arc<str> = Arc::<str>::from("");
let mut t_1397: Arc<str> = Arc::<str>::from("");
let mut r_1398: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut v_1399: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_1400: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut v_1401: Arc<str> = Arc::<str>::from("");
let mut r_1402: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut v_1403: Arc<str> = Arc::<str>::from("");
let mut r_1404: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut v_1405: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1406: Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_EventKind| -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>);
let mut t_1407: Tstd_Set_e3297a79 = Tstd_Set_e3297a79::__nm_zero();
let mut t_1408: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1409: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut v_1410: Arc<str> = Arc::<str>::from("");
let mut r_1411: Tstrata_types_Result_c0ed982e = Tstrata_types_Result_c0ed982e::__nm_zero();
let mut r_1412: Tstrata_types_Result_c0ed982e = Tstrata_types_Result_c0ed982e::__nm_zero();
let mut v_1413: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut t_1414: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut v_1415: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1416: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1417: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_1418: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_1419: Arc<str> = Arc::<str>::from("");
let mut t_1420: u64 = 0u64;
let mut t_1421: u64 = 0u64;
let mut v_1423: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1424: Big = Big::default();
let mut t_1425: Big = Big::default();
let mut t_1426: u8 = 0u8;
let mut t_1427: Big = Big::default();
let mut t_1428: Big = Big::default();
let mut t_1429: u8 = 0u8;
let mut t_1430: u8 = 0u8;
let mut r_1431: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1432: Arc<str> = Arc::<str>::from("");
let mut t_1433: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_1434: Arc<str> = Arc::<str>::from("");
let mut r_1435: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_1436: Arc<str> = Arc::<str>::from("");
let mut r_1437: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_1438: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1439: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1440: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1441: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1442: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut v_1443: Arc<str> = Arc::<str>::from("");
let mut r_1444: Tstrata_types_Result_ec18d034 = Tstrata_types_Result_ec18d034::__nm_zero();
let mut r_1445: Tstrata_types_Result_ec18d034 = Tstrata_types_Result_ec18d034::__nm_zero();
let mut v_1446: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_1447: Tstrata_types_Selector = Tstrata_types_Selector::__nm_zero();
let mut v_1448: Arc<str> = Arc::<str>::from("");
let mut r_1449: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1450: Arc<str> = Arc::<str>::from("");
let mut r_1451: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1452: Arc<str> = Arc::<str>::from("");
let mut r_1453: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1454: Arc<str> = Arc::<str>::from("");
let mut r_1455: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1456: Arc<str> = Arc::<str>::from("");
let mut r_1457: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
{ let __nm_s = cp_4;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_5 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C0) };
r_1284 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_5)) };
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_6 = __f0.clone();
t_7 = __nm_bofu((((v_6.len() as u64)) as u128));
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_7, t_8);
if (t_9) != 0 {
r_1283 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(Arc::<str>::from("segments names no segment"))) };
} else {
t_10 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_11 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_10)) };
t_12 = t_11;
t_14 = 0u64;
t_15 = (v_6.len() as u64);
'l_L_16: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = v_6[__nm_ix(t_14)].clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
v_17 = __f0.clone();
t_18 = k_std_str_is_ascii_64b7761e(t_13.clone());
if (t_18) != 0 {
t_19 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
t_20 = Big::S(32i64);
t_21 = __nm_beq(t_19, t_20);
if (t_21) != 0 {
t_45 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_22(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_46 = k_std_str_bytes_33c0a508(t_13.clone());
t_47 = k_std_array_all_2c953a97_u(t_45, t_46);
if (t_47) != 0 {
t_48 = k_std_str_lower_ascii_e68674d5(t_13.clone());
t_49 = Big::S(0i64);
t_50 = Big::S(8i64);
t_51 = __nm_bofu(((__nm_sblen(&*(t_48.clone()))) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), t_49.clone())) | (__nm_blt(__nm_bsub(t_51.clone(), t_49.clone()), t_50.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_52 = (((__nm_btos(t_49.clone())) as u64)).wrapping_add(((__nm_btos(t_50.clone())) as u64));
if ((((((__nm_sbound(&*(t_48.clone()), ((__nm_btos(t_49.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_48.clone()), t_52)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_53 = __nm_sslice(&*(t_48), ((__nm_btos(t_49)) as u64), ((__nm_btos(t_50)) as u64));
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from("-")));
t_55 = k_std_str_lower_ascii_e68674d5(t_13.clone());
t_56 = Big::S(8i64);
t_57 = Big::S(4i64);
t_58 = __nm_bofu(((__nm_sblen(&*(t_55.clone()))) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), t_56.clone())) | (__nm_blt(__nm_bsub(t_58.clone(), t_56.clone()), t_57.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_59 = (((__nm_btos(t_56.clone())) as u64)).wrapping_add(((__nm_btos(t_57.clone())) as u64));
if ((((((__nm_sbound(&*(t_55.clone()), ((__nm_btos(t_56.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_55.clone()), t_59)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_60 = __nm_sslice(&*(t_55), ((__nm_btos(t_56)) as u64), ((__nm_btos(t_57)) as u64));
t_61 = __nm_cat(&*(t_54), &*(t_60));
t_62 = __nm_cat(&*(t_61), &*(Arc::<str>::from("-")));
t_63 = k_std_str_lower_ascii_e68674d5(t_13.clone());
t_64 = Big::S(12i64);
t_65 = Big::S(4i64);
t_66 = __nm_bofu(((__nm_sblen(&*(t_63.clone()))) as u128));
if (((__nm_blt(t_64.clone(), Big::S(0i64))) | (((__nm_blt(t_65.clone(), Big::S(0i64))) | (((__nm_blt(t_66.clone(), t_64.clone())) | (__nm_blt(__nm_bsub(t_66.clone(), t_64.clone()), t_65.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_67 = (((__nm_btos(t_64.clone())) as u64)).wrapping_add(((__nm_btos(t_65.clone())) as u64));
if ((((((__nm_sbound(&*(t_63.clone()), ((__nm_btos(t_64.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_63.clone()), t_67)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_68 = __nm_sslice(&*(t_63), ((__nm_btos(t_64)) as u64), ((__nm_btos(t_65)) as u64));
t_69 = __nm_cat(&*(t_62), &*(t_68));
t_70 = __nm_cat(&*(t_69), &*(Arc::<str>::from("-")));
t_71 = k_std_str_lower_ascii_e68674d5(t_13.clone());
t_72 = Big::S(16i64);
t_73 = Big::S(4i64);
t_74 = __nm_bofu(((__nm_sblen(&*(t_71.clone()))) as u128));
if (((__nm_blt(t_72.clone(), Big::S(0i64))) | (((__nm_blt(t_73.clone(), Big::S(0i64))) | (((__nm_blt(t_74.clone(), t_72.clone())) | (__nm_blt(__nm_bsub(t_74.clone(), t_72.clone()), t_73.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_75 = (((__nm_btos(t_72.clone())) as u64)).wrapping_add(((__nm_btos(t_73.clone())) as u64));
if ((((((__nm_sbound(&*(t_71.clone()), ((__nm_btos(t_72.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_71.clone()), t_75)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_76 = __nm_sslice(&*(t_71), ((__nm_btos(t_72)) as u64), ((__nm_btos(t_73)) as u64));
t_77 = __nm_cat(&*(t_70), &*(t_76));
t_78 = __nm_cat(&*(t_77), &*(Arc::<str>::from("-")));
t_79 = k_std_str_lower_ascii_e68674d5(t_13.clone());
t_80 = Big::S(20i64);
t_81 = Big::S(12i64);
t_82 = __nm_bofu(((__nm_sblen(&*(t_79.clone()))) as u128));
if (((__nm_blt(t_80.clone(), Big::S(0i64))) | (((__nm_blt(t_81.clone(), Big::S(0i64))) | (((__nm_blt(t_82.clone(), t_80.clone())) | (__nm_blt(__nm_bsub(t_82.clone(), t_80.clone()), t_81.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_83 = (((__nm_btos(t_80.clone())) as u64)).wrapping_add(((__nm_btos(t_81.clone())) as u64));
if ((((((__nm_sbound(&*(t_79.clone()), ((__nm_btos(t_80.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_79.clone()), t_83)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_84 = __nm_sslice(&*(t_79), ((__nm_btos(t_80)) as u64), ((__nm_btos(t_81)) as u64));
t_85 = __nm_cat(&*(t_78), &*(t_84));
r_86 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_85)) };
} else {
r_86 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1262 = r_86;
} else {
t_87 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
t_88 = Big::S(36i64);
t_89 = __nm_beq(t_87, t_88);
if (t_89) != 0 {
t_90 = Big::S(8i64);
t_91 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_90.clone(), Big::S(0i64))) | (__nm_ble(t_91, t_90.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_92 = __nm_sbat(&*(t_13.clone()), ((__nm_btos(t_90)) as u64));
t_93 = __nm_bofu(((t_92) as u128));
t_94 = Big::S(45i64);
t_95 = __nm_beq(t_93, t_94);
t_96 = Big::S(13i64);
t_97 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_96.clone(), Big::S(0i64))) | (__nm_ble(t_97, t_96.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_98 = __nm_sbat(&*(t_13.clone()), ((__nm_btos(t_96)) as u64));
t_99 = __nm_bofu(((t_98) as u128));
t_100 = Big::S(45i64);
t_101 = __nm_beq(t_99, t_100);
t_102 = ((t_95) & (t_101));
t_103 = Big::S(18i64);
t_104 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_103.clone(), Big::S(0i64))) | (__nm_ble(t_104, t_103.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_105 = __nm_sbat(&*(t_13.clone()), ((__nm_btos(t_103)) as u64));
t_106 = __nm_bofu(((t_105) as u128));
t_107 = Big::S(45i64);
t_108 = __nm_beq(t_106, t_107);
t_109 = ((t_102) & (t_108));
t_110 = Big::S(23i64);
t_111 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_110.clone(), Big::S(0i64))) | (__nm_ble(t_111, t_110.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_112 = __nm_sbat(&*(t_13.clone()), ((__nm_btos(t_110)) as u64));
t_113 = __nm_bofu(((t_112) as u128));
t_114 = Big::S(45i64);
t_115 = __nm_beq(t_113, t_114);
t_116 = ((t_109) & (t_115));
if (t_116) != 0 {
t_140 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_117(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_141 = Big::S(0i64);
t_142 = Big::S(8i64);
t_143 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_141.clone(), Big::S(0i64))) | (((__nm_blt(t_142.clone(), Big::S(0i64))) | (((__nm_blt(t_143.clone(), t_141.clone())) | (__nm_blt(__nm_bsub(t_143.clone(), t_141.clone()), t_142.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_144 = (((__nm_btos(t_141.clone())) as u64)).wrapping_add(((__nm_btos(t_142.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_141.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_144)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_145 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_141)) as u64), ((__nm_btos(t_142)) as u64));
t_146 = Big::S(9i64);
t_147 = Big::S(4i64);
t_148 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_146.clone(), Big::S(0i64))) | (((__nm_blt(t_147.clone(), Big::S(0i64))) | (((__nm_blt(t_148.clone(), t_146.clone())) | (__nm_blt(__nm_bsub(t_148.clone(), t_146.clone()), t_147.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_149 = (((__nm_btos(t_146.clone())) as u64)).wrapping_add(((__nm_btos(t_147.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_146.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_149)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_150 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_146)) as u64), ((__nm_btos(t_147)) as u64));
t_151 = __nm_cat(&*(t_145), &*(t_150));
t_152 = Big::S(14i64);
t_153 = Big::S(4i64);
t_154 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_152.clone(), Big::S(0i64))) | (((__nm_blt(t_153.clone(), Big::S(0i64))) | (((__nm_blt(t_154.clone(), t_152.clone())) | (__nm_blt(__nm_bsub(t_154.clone(), t_152.clone()), t_153.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_155 = (((__nm_btos(t_152.clone())) as u64)).wrapping_add(((__nm_btos(t_153.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_152.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_155)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_156 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_152)) as u64), ((__nm_btos(t_153)) as u64));
t_157 = __nm_cat(&*(t_151), &*(t_156));
t_158 = Big::S(19i64);
t_159 = Big::S(4i64);
t_160 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_158.clone(), Big::S(0i64))) | (((__nm_blt(t_159.clone(), Big::S(0i64))) | (((__nm_blt(t_160.clone(), t_158.clone())) | (__nm_blt(__nm_bsub(t_160.clone(), t_158.clone()), t_159.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_161 = (((__nm_btos(t_158.clone())) as u64)).wrapping_add(((__nm_btos(t_159.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_158.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_161)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_162 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_158)) as u64), ((__nm_btos(t_159)) as u64));
t_163 = __nm_cat(&*(t_157), &*(t_162));
t_164 = Big::S(24i64);
t_165 = Big::S(12i64);
t_166 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_164.clone(), Big::S(0i64))) | (((__nm_blt(t_165.clone(), Big::S(0i64))) | (((__nm_blt(t_166.clone(), t_164.clone())) | (__nm_blt(__nm_bsub(t_166.clone(), t_164.clone()), t_165.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_167 = (((__nm_btos(t_164.clone())) as u64)).wrapping_add(((__nm_btos(t_165.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_164.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_167)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_168 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_164)) as u64), ((__nm_btos(t_165)) as u64));
t_169 = __nm_cat(&*(t_163), &*(t_168));
t_170 = k_std_str_bytes_33c0a508(t_169);
t_171 = k_std_array_all_2c953a97_u(t_140, t_170);
if (t_171) != 0 {
t_172 = Big::S(0i64);
t_173 = Big::S(8i64);
t_174 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_172.clone(), Big::S(0i64))) | (((__nm_blt(t_173.clone(), Big::S(0i64))) | (((__nm_blt(t_174.clone(), t_172.clone())) | (__nm_blt(__nm_bsub(t_174.clone(), t_172.clone()), t_173.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_175 = (((__nm_btos(t_172.clone())) as u64)).wrapping_add(((__nm_btos(t_173.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_172.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_175)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_176 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_172)) as u64), ((__nm_btos(t_173)) as u64));
t_177 = Big::S(9i64);
t_178 = Big::S(4i64);
t_179 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_177.clone(), Big::S(0i64))) | (((__nm_blt(t_178.clone(), Big::S(0i64))) | (((__nm_blt(t_179.clone(), t_177.clone())) | (__nm_blt(__nm_bsub(t_179.clone(), t_177.clone()), t_178.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_180 = (((__nm_btos(t_177.clone())) as u64)).wrapping_add(((__nm_btos(t_178.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_177.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_180)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_181 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_177)) as u64), ((__nm_btos(t_178)) as u64));
t_182 = __nm_cat(&*(t_176), &*(t_181));
t_183 = Big::S(14i64);
t_184 = Big::S(4i64);
t_185 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_183.clone(), Big::S(0i64))) | (((__nm_blt(t_184.clone(), Big::S(0i64))) | (((__nm_blt(t_185.clone(), t_183.clone())) | (__nm_blt(__nm_bsub(t_185.clone(), t_183.clone()), t_184.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_186 = (((__nm_btos(t_183.clone())) as u64)).wrapping_add(((__nm_btos(t_184.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_183.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_186)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_187 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_183)) as u64), ((__nm_btos(t_184)) as u64));
t_188 = __nm_cat(&*(t_182), &*(t_187));
t_189 = Big::S(19i64);
t_190 = Big::S(4i64);
t_191 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_189.clone(), Big::S(0i64))) | (((__nm_blt(t_190.clone(), Big::S(0i64))) | (((__nm_blt(t_191.clone(), t_189.clone())) | (__nm_blt(__nm_bsub(t_191.clone(), t_189.clone()), t_190.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_192 = (((__nm_btos(t_189.clone())) as u64)).wrapping_add(((__nm_btos(t_190.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_189.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_192)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_193 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_189)) as u64), ((__nm_btos(t_190)) as u64));
t_194 = __nm_cat(&*(t_188), &*(t_193));
t_195 = Big::S(24i64);
t_196 = Big::S(12i64);
t_197 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_195.clone(), Big::S(0i64))) | (((__nm_blt(t_196.clone(), Big::S(0i64))) | (((__nm_blt(t_197.clone(), t_195.clone())) | (__nm_blt(__nm_bsub(t_197.clone(), t_195.clone()), t_196.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_198 = (((__nm_btos(t_195.clone())) as u64)).wrapping_add(((__nm_btos(t_196.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_195.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_198)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_199 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_195)) as u64), ((__nm_btos(t_196)) as u64));
t_200 = __nm_cat(&*(t_194), &*(t_199));
t_201 = k_std_str_lower_ascii_e68674d5(t_200);
t_202 = Big::S(0i64);
t_203 = Big::S(8i64);
t_204 = __nm_bofu(((__nm_sblen(&*(t_201.clone()))) as u128));
if (((__nm_blt(t_202.clone(), Big::S(0i64))) | (((__nm_blt(t_203.clone(), Big::S(0i64))) | (((__nm_blt(t_204.clone(), t_202.clone())) | (__nm_blt(__nm_bsub(t_204.clone(), t_202.clone()), t_203.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_205 = (((__nm_btos(t_202.clone())) as u64)).wrapping_add(((__nm_btos(t_203.clone())) as u64));
if ((((((__nm_sbound(&*(t_201.clone()), ((__nm_btos(t_202.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_201.clone()), t_205)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_206 = __nm_sslice(&*(t_201), ((__nm_btos(t_202)) as u64), ((__nm_btos(t_203)) as u64));
t_207 = __nm_cat(&*(t_206), &*(Arc::<str>::from("-")));
t_208 = Big::S(0i64);
t_209 = Big::S(8i64);
t_210 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_208.clone(), Big::S(0i64))) | (((__nm_blt(t_209.clone(), Big::S(0i64))) | (((__nm_blt(t_210.clone(), t_208.clone())) | (__nm_blt(__nm_bsub(t_210.clone(), t_208.clone()), t_209.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_211 = (((__nm_btos(t_208.clone())) as u64)).wrapping_add(((__nm_btos(t_209.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_208.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_211)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_212 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_208)) as u64), ((__nm_btos(t_209)) as u64));
t_213 = Big::S(9i64);
t_214 = Big::S(4i64);
t_215 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_213.clone(), Big::S(0i64))) | (((__nm_blt(t_214.clone(), Big::S(0i64))) | (((__nm_blt(t_215.clone(), t_213.clone())) | (__nm_blt(__nm_bsub(t_215.clone(), t_213.clone()), t_214.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_216 = (((__nm_btos(t_213.clone())) as u64)).wrapping_add(((__nm_btos(t_214.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_213.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_216)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_217 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_213)) as u64), ((__nm_btos(t_214)) as u64));
t_218 = __nm_cat(&*(t_212), &*(t_217));
t_219 = Big::S(14i64);
t_220 = Big::S(4i64);
t_221 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_219.clone(), Big::S(0i64))) | (((__nm_blt(t_220.clone(), Big::S(0i64))) | (((__nm_blt(t_221.clone(), t_219.clone())) | (__nm_blt(__nm_bsub(t_221.clone(), t_219.clone()), t_220.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_222 = (((__nm_btos(t_219.clone())) as u64)).wrapping_add(((__nm_btos(t_220.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_219.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_222)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_223 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_219)) as u64), ((__nm_btos(t_220)) as u64));
t_224 = __nm_cat(&*(t_218), &*(t_223));
t_225 = Big::S(19i64);
t_226 = Big::S(4i64);
t_227 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_225.clone(), Big::S(0i64))) | (((__nm_blt(t_226.clone(), Big::S(0i64))) | (((__nm_blt(t_227.clone(), t_225.clone())) | (__nm_blt(__nm_bsub(t_227.clone(), t_225.clone()), t_226.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_228 = (((__nm_btos(t_225.clone())) as u64)).wrapping_add(((__nm_btos(t_226.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_225.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_228)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_229 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_225)) as u64), ((__nm_btos(t_226)) as u64));
t_230 = __nm_cat(&*(t_224), &*(t_229));
t_231 = Big::S(24i64);
t_232 = Big::S(12i64);
t_233 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_231.clone(), Big::S(0i64))) | (((__nm_blt(t_232.clone(), Big::S(0i64))) | (((__nm_blt(t_233.clone(), t_231.clone())) | (__nm_blt(__nm_bsub(t_233.clone(), t_231.clone()), t_232.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_234 = (((__nm_btos(t_231.clone())) as u64)).wrapping_add(((__nm_btos(t_232.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_231.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_234)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_235 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_231)) as u64), ((__nm_btos(t_232)) as u64));
t_236 = __nm_cat(&*(t_230), &*(t_235));
t_237 = k_std_str_lower_ascii_e68674d5(t_236);
t_238 = Big::S(8i64);
t_239 = Big::S(4i64);
t_240 = __nm_bofu(((__nm_sblen(&*(t_237.clone()))) as u128));
if (((__nm_blt(t_238.clone(), Big::S(0i64))) | (((__nm_blt(t_239.clone(), Big::S(0i64))) | (((__nm_blt(t_240.clone(), t_238.clone())) | (__nm_blt(__nm_bsub(t_240.clone(), t_238.clone()), t_239.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_241 = (((__nm_btos(t_238.clone())) as u64)).wrapping_add(((__nm_btos(t_239.clone())) as u64));
if ((((((__nm_sbound(&*(t_237.clone()), ((__nm_btos(t_238.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_237.clone()), t_241)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_242 = __nm_sslice(&*(t_237), ((__nm_btos(t_238)) as u64), ((__nm_btos(t_239)) as u64));
t_243 = __nm_cat(&*(t_207), &*(t_242));
t_244 = __nm_cat(&*(t_243), &*(Arc::<str>::from("-")));
t_245 = Big::S(0i64);
t_246 = Big::S(8i64);
t_247 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_245.clone(), Big::S(0i64))) | (((__nm_blt(t_246.clone(), Big::S(0i64))) | (((__nm_blt(t_247.clone(), t_245.clone())) | (__nm_blt(__nm_bsub(t_247.clone(), t_245.clone()), t_246.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_248 = (((__nm_btos(t_245.clone())) as u64)).wrapping_add(((__nm_btos(t_246.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_245.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_248)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_249 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_245)) as u64), ((__nm_btos(t_246)) as u64));
t_250 = Big::S(9i64);
t_251 = Big::S(4i64);
t_252 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_250.clone(), Big::S(0i64))) | (((__nm_blt(t_251.clone(), Big::S(0i64))) | (((__nm_blt(t_252.clone(), t_250.clone())) | (__nm_blt(__nm_bsub(t_252.clone(), t_250.clone()), t_251.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_253 = (((__nm_btos(t_250.clone())) as u64)).wrapping_add(((__nm_btos(t_251.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_250.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_253)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_254 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_250)) as u64), ((__nm_btos(t_251)) as u64));
t_255 = __nm_cat(&*(t_249), &*(t_254));
t_256 = Big::S(14i64);
t_257 = Big::S(4i64);
t_258 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_256.clone(), Big::S(0i64))) | (((__nm_blt(t_257.clone(), Big::S(0i64))) | (((__nm_blt(t_258.clone(), t_256.clone())) | (__nm_blt(__nm_bsub(t_258.clone(), t_256.clone()), t_257.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_259 = (((__nm_btos(t_256.clone())) as u64)).wrapping_add(((__nm_btos(t_257.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_256.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_259)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_260 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_256)) as u64), ((__nm_btos(t_257)) as u64));
t_261 = __nm_cat(&*(t_255), &*(t_260));
t_262 = Big::S(19i64);
t_263 = Big::S(4i64);
t_264 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_262.clone(), Big::S(0i64))) | (((__nm_blt(t_263.clone(), Big::S(0i64))) | (((__nm_blt(t_264.clone(), t_262.clone())) | (__nm_blt(__nm_bsub(t_264.clone(), t_262.clone()), t_263.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_265 = (((__nm_btos(t_262.clone())) as u64)).wrapping_add(((__nm_btos(t_263.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_262.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_265)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_266 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_262)) as u64), ((__nm_btos(t_263)) as u64));
t_267 = __nm_cat(&*(t_261), &*(t_266));
t_268 = Big::S(24i64);
t_269 = Big::S(12i64);
t_270 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_268.clone(), Big::S(0i64))) | (((__nm_blt(t_269.clone(), Big::S(0i64))) | (((__nm_blt(t_270.clone(), t_268.clone())) | (__nm_blt(__nm_bsub(t_270.clone(), t_268.clone()), t_269.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_271 = (((__nm_btos(t_268.clone())) as u64)).wrapping_add(((__nm_btos(t_269.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_268.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_271)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_272 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_268)) as u64), ((__nm_btos(t_269)) as u64));
t_273 = __nm_cat(&*(t_267), &*(t_272));
t_274 = k_std_str_lower_ascii_e68674d5(t_273);
t_275 = Big::S(12i64);
t_276 = Big::S(4i64);
t_277 = __nm_bofu(((__nm_sblen(&*(t_274.clone()))) as u128));
if (((__nm_blt(t_275.clone(), Big::S(0i64))) | (((__nm_blt(t_276.clone(), Big::S(0i64))) | (((__nm_blt(t_277.clone(), t_275.clone())) | (__nm_blt(__nm_bsub(t_277.clone(), t_275.clone()), t_276.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_278 = (((__nm_btos(t_275.clone())) as u64)).wrapping_add(((__nm_btos(t_276.clone())) as u64));
if ((((((__nm_sbound(&*(t_274.clone()), ((__nm_btos(t_275.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_274.clone()), t_278)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_279 = __nm_sslice(&*(t_274), ((__nm_btos(t_275)) as u64), ((__nm_btos(t_276)) as u64));
t_280 = __nm_cat(&*(t_244), &*(t_279));
t_281 = __nm_cat(&*(t_280), &*(Arc::<str>::from("-")));
t_282 = Big::S(0i64);
t_283 = Big::S(8i64);
t_284 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_282.clone(), Big::S(0i64))) | (((__nm_blt(t_283.clone(), Big::S(0i64))) | (((__nm_blt(t_284.clone(), t_282.clone())) | (__nm_blt(__nm_bsub(t_284.clone(), t_282.clone()), t_283.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_285 = (((__nm_btos(t_282.clone())) as u64)).wrapping_add(((__nm_btos(t_283.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_282.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_285)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_286 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_282)) as u64), ((__nm_btos(t_283)) as u64));
t_287 = Big::S(9i64);
t_288 = Big::S(4i64);
t_289 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_287.clone(), Big::S(0i64))) | (((__nm_blt(t_288.clone(), Big::S(0i64))) | (((__nm_blt(t_289.clone(), t_287.clone())) | (__nm_blt(__nm_bsub(t_289.clone(), t_287.clone()), t_288.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_290 = (((__nm_btos(t_287.clone())) as u64)).wrapping_add(((__nm_btos(t_288.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_287.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_290)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_291 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_287)) as u64), ((__nm_btos(t_288)) as u64));
t_292 = __nm_cat(&*(t_286), &*(t_291));
t_293 = Big::S(14i64);
t_294 = Big::S(4i64);
t_295 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_293.clone(), Big::S(0i64))) | (((__nm_blt(t_294.clone(), Big::S(0i64))) | (((__nm_blt(t_295.clone(), t_293.clone())) | (__nm_blt(__nm_bsub(t_295.clone(), t_293.clone()), t_294.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_296 = (((__nm_btos(t_293.clone())) as u64)).wrapping_add(((__nm_btos(t_294.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_293.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_296)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_297 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_293)) as u64), ((__nm_btos(t_294)) as u64));
t_298 = __nm_cat(&*(t_292), &*(t_297));
t_299 = Big::S(19i64);
t_300 = Big::S(4i64);
t_301 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_299.clone(), Big::S(0i64))) | (((__nm_blt(t_300.clone(), Big::S(0i64))) | (((__nm_blt(t_301.clone(), t_299.clone())) | (__nm_blt(__nm_bsub(t_301.clone(), t_299.clone()), t_300.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_302 = (((__nm_btos(t_299.clone())) as u64)).wrapping_add(((__nm_btos(t_300.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_299.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_302)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_303 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_299)) as u64), ((__nm_btos(t_300)) as u64));
t_304 = __nm_cat(&*(t_298), &*(t_303));
t_305 = Big::S(24i64);
t_306 = Big::S(12i64);
t_307 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_305.clone(), Big::S(0i64))) | (((__nm_blt(t_306.clone(), Big::S(0i64))) | (((__nm_blt(t_307.clone(), t_305.clone())) | (__nm_blt(__nm_bsub(t_307.clone(), t_305.clone()), t_306.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_308 = (((__nm_btos(t_305.clone())) as u64)).wrapping_add(((__nm_btos(t_306.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_305.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_308)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_309 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_305)) as u64), ((__nm_btos(t_306)) as u64));
t_310 = __nm_cat(&*(t_304), &*(t_309));
t_311 = k_std_str_lower_ascii_e68674d5(t_310);
t_312 = Big::S(16i64);
t_313 = Big::S(4i64);
t_314 = __nm_bofu(((__nm_sblen(&*(t_311.clone()))) as u128));
if (((__nm_blt(t_312.clone(), Big::S(0i64))) | (((__nm_blt(t_313.clone(), Big::S(0i64))) | (((__nm_blt(t_314.clone(), t_312.clone())) | (__nm_blt(__nm_bsub(t_314.clone(), t_312.clone()), t_313.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_315 = (((__nm_btos(t_312.clone())) as u64)).wrapping_add(((__nm_btos(t_313.clone())) as u64));
if ((((((__nm_sbound(&*(t_311.clone()), ((__nm_btos(t_312.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_311.clone()), t_315)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_316 = __nm_sslice(&*(t_311), ((__nm_btos(t_312)) as u64), ((__nm_btos(t_313)) as u64));
t_317 = __nm_cat(&*(t_281), &*(t_316));
t_318 = __nm_cat(&*(t_317), &*(Arc::<str>::from("-")));
t_319 = Big::S(0i64);
t_320 = Big::S(8i64);
t_321 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_319.clone(), Big::S(0i64))) | (((__nm_blt(t_320.clone(), Big::S(0i64))) | (((__nm_blt(t_321.clone(), t_319.clone())) | (__nm_blt(__nm_bsub(t_321.clone(), t_319.clone()), t_320.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_322 = (((__nm_btos(t_319.clone())) as u64)).wrapping_add(((__nm_btos(t_320.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_319.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_322)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_323 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_319)) as u64), ((__nm_btos(t_320)) as u64));
t_324 = Big::S(9i64);
t_325 = Big::S(4i64);
t_326 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (((__nm_blt(t_325.clone(), Big::S(0i64))) | (((__nm_blt(t_326.clone(), t_324.clone())) | (__nm_blt(__nm_bsub(t_326.clone(), t_324.clone()), t_325.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_327 = (((__nm_btos(t_324.clone())) as u64)).wrapping_add(((__nm_btos(t_325.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_324.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_327)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_328 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_324)) as u64), ((__nm_btos(t_325)) as u64));
t_329 = __nm_cat(&*(t_323), &*(t_328));
t_330 = Big::S(14i64);
t_331 = Big::S(4i64);
t_332 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_330.clone(), Big::S(0i64))) | (((__nm_blt(t_331.clone(), Big::S(0i64))) | (((__nm_blt(t_332.clone(), t_330.clone())) | (__nm_blt(__nm_bsub(t_332.clone(), t_330.clone()), t_331.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_333 = (((__nm_btos(t_330.clone())) as u64)).wrapping_add(((__nm_btos(t_331.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_330.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_333)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_334 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_330)) as u64), ((__nm_btos(t_331)) as u64));
t_335 = __nm_cat(&*(t_329), &*(t_334));
t_336 = Big::S(19i64);
t_337 = Big::S(4i64);
t_338 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_336.clone(), Big::S(0i64))) | (((__nm_blt(t_337.clone(), Big::S(0i64))) | (((__nm_blt(t_338.clone(), t_336.clone())) | (__nm_blt(__nm_bsub(t_338.clone(), t_336.clone()), t_337.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_339 = (((__nm_btos(t_336.clone())) as u64)).wrapping_add(((__nm_btos(t_337.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_336.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_339)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_340 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_336)) as u64), ((__nm_btos(t_337)) as u64));
t_341 = __nm_cat(&*(t_335), &*(t_340));
t_342 = Big::S(24i64);
t_343 = Big::S(12i64);
t_344 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_342.clone(), Big::S(0i64))) | (((__nm_blt(t_343.clone(), Big::S(0i64))) | (((__nm_blt(t_344.clone(), t_342.clone())) | (__nm_blt(__nm_bsub(t_344.clone(), t_342.clone()), t_343.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_345 = (((__nm_btos(t_342.clone())) as u64)).wrapping_add(((__nm_btos(t_343.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_342.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_345)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_346 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_342)) as u64), ((__nm_btos(t_343)) as u64));
t_347 = __nm_cat(&*(t_341), &*(t_346));
t_348 = k_std_str_lower_ascii_e68674d5(t_347);
t_349 = Big::S(20i64);
t_350 = Big::S(12i64);
t_351 = __nm_bofu(((__nm_sblen(&*(t_348.clone()))) as u128));
if (((__nm_blt(t_349.clone(), Big::S(0i64))) | (((__nm_blt(t_350.clone(), Big::S(0i64))) | (((__nm_blt(t_351.clone(), t_349.clone())) | (__nm_blt(__nm_bsub(t_351.clone(), t_349.clone()), t_350.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_352 = (((__nm_btos(t_349.clone())) as u64)).wrapping_add(((__nm_btos(t_350.clone())) as u64));
if ((((((__nm_sbound(&*(t_348.clone()), ((__nm_btos(t_349.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_348.clone()), t_352)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_353 = __nm_sslice(&*(t_348), ((__nm_btos(t_349)) as u64), ((__nm_btos(t_350)) as u64));
t_354 = __nm_cat(&*(t_318), &*(t_353));
r_355 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_354)) };
} else {
r_355 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_356 = r_355;
} else {
r_356 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1261 = r_356;
} else {
t_357 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
t_358 = Big::S(38i64);
t_359 = __nm_beq(t_357, t_358);
if (t_359) != 0 {
t_360 = Big::S(0i64);
t_361 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_360.clone(), Big::S(0i64))) | (__nm_ble(t_361, t_360.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_362 = __nm_sbat(&*(t_13.clone()), ((__nm_btos(t_360)) as u64));
t_363 = __nm_bofu(((t_362) as u128));
t_364 = Big::S(123i64);
t_365 = __nm_beq(t_363, t_364);
t_366 = Big::S(37i64);
t_367 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_366.clone(), Big::S(0i64))) | (__nm_ble(t_367, t_366.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_368 = __nm_sbat(&*(t_13.clone()), ((__nm_btos(t_366)) as u64));
t_369 = __nm_bofu(((t_368) as u128));
t_370 = Big::S(125i64);
t_371 = __nm_beq(t_369, t_370);
t_372 = ((t_365) & (t_371));
if (t_372) != 0 {
t_373 = Big::S(1i64);
t_374 = Big::S(36i64);
t_375 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_373.clone(), Big::S(0i64))) | (((__nm_blt(t_374.clone(), Big::S(0i64))) | (((__nm_blt(t_375.clone(), t_373.clone())) | (__nm_blt(__nm_bsub(t_375.clone(), t_373.clone()), t_374.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_376 = (((__nm_btos(t_373.clone())) as u64)).wrapping_add(((__nm_btos(t_374.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_373.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_376)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_377 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_373)) as u64), ((__nm_btos(t_374)) as u64));
t_378 = Big::S(8i64);
t_379 = __nm_bofu(((__nm_sblen(&*(t_377.clone()))) as u128));
if (((__nm_blt(t_378.clone(), Big::S(0i64))) | (__nm_ble(t_379, t_378.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_380 = __nm_sbat(&*(t_377), ((__nm_btos(t_378)) as u64));
t_381 = __nm_bofu(((t_380) as u128));
t_382 = Big::S(45i64);
t_383 = __nm_beq(t_381, t_382);
t_384 = Big::S(1i64);
t_385 = Big::S(36i64);
t_386 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_384.clone(), Big::S(0i64))) | (((__nm_blt(t_385.clone(), Big::S(0i64))) | (((__nm_blt(t_386.clone(), t_384.clone())) | (__nm_blt(__nm_bsub(t_386.clone(), t_384.clone()), t_385.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_387 = (((__nm_btos(t_384.clone())) as u64)).wrapping_add(((__nm_btos(t_385.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_384.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_387)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_388 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_384)) as u64), ((__nm_btos(t_385)) as u64));
t_389 = Big::S(13i64);
t_390 = __nm_bofu(((__nm_sblen(&*(t_388.clone()))) as u128));
if (((__nm_blt(t_389.clone(), Big::S(0i64))) | (__nm_ble(t_390, t_389.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_391 = __nm_sbat(&*(t_388), ((__nm_btos(t_389)) as u64));
t_392 = __nm_bofu(((t_391) as u128));
t_393 = Big::S(45i64);
t_394 = __nm_beq(t_392, t_393);
t_395 = ((t_383) & (t_394));
t_396 = Big::S(1i64);
t_397 = Big::S(36i64);
t_398 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_396.clone(), Big::S(0i64))) | (((__nm_blt(t_397.clone(), Big::S(0i64))) | (((__nm_blt(t_398.clone(), t_396.clone())) | (__nm_blt(__nm_bsub(t_398.clone(), t_396.clone()), t_397.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_399 = (((__nm_btos(t_396.clone())) as u64)).wrapping_add(((__nm_btos(t_397.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_396.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_399)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_400 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_396)) as u64), ((__nm_btos(t_397)) as u64));
t_401 = Big::S(18i64);
t_402 = __nm_bofu(((__nm_sblen(&*(t_400.clone()))) as u128));
if (((__nm_blt(t_401.clone(), Big::S(0i64))) | (__nm_ble(t_402, t_401.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_403 = __nm_sbat(&*(t_400), ((__nm_btos(t_401)) as u64));
t_404 = __nm_bofu(((t_403) as u128));
t_405 = Big::S(45i64);
t_406 = __nm_beq(t_404, t_405);
t_407 = ((t_395) & (t_406));
t_408 = Big::S(1i64);
t_409 = Big::S(36i64);
t_410 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_408.clone(), Big::S(0i64))) | (((__nm_blt(t_409.clone(), Big::S(0i64))) | (((__nm_blt(t_410.clone(), t_408.clone())) | (__nm_blt(__nm_bsub(t_410.clone(), t_408.clone()), t_409.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_411 = (((__nm_btos(t_408.clone())) as u64)).wrapping_add(((__nm_btos(t_409.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_408.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_411)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_412 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_408)) as u64), ((__nm_btos(t_409)) as u64));
t_413 = Big::S(23i64);
t_414 = __nm_bofu(((__nm_sblen(&*(t_412.clone()))) as u128));
if (((__nm_blt(t_413.clone(), Big::S(0i64))) | (__nm_ble(t_414, t_413.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_415 = __nm_sbat(&*(t_412), ((__nm_btos(t_413)) as u64));
t_416 = __nm_bofu(((t_415) as u128));
t_417 = Big::S(45i64);
t_418 = __nm_beq(t_416, t_417);
t_419 = ((t_407) & (t_418));
if (t_419) != 0 {
t_443 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_420(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_444 = Big::S(1i64);
t_445 = Big::S(36i64);
t_446 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_444.clone(), Big::S(0i64))) | (((__nm_blt(t_445.clone(), Big::S(0i64))) | (((__nm_blt(t_446.clone(), t_444.clone())) | (__nm_blt(__nm_bsub(t_446.clone(), t_444.clone()), t_445.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_447 = (((__nm_btos(t_444.clone())) as u64)).wrapping_add(((__nm_btos(t_445.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_444.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_447)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_448 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_444)) as u64), ((__nm_btos(t_445)) as u64));
t_449 = Big::S(0i64);
t_450 = Big::S(8i64);
t_451 = __nm_bofu(((__nm_sblen(&*(t_448.clone()))) as u128));
if (((__nm_blt(t_449.clone(), Big::S(0i64))) | (((__nm_blt(t_450.clone(), Big::S(0i64))) | (((__nm_blt(t_451.clone(), t_449.clone())) | (__nm_blt(__nm_bsub(t_451.clone(), t_449.clone()), t_450.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_452 = (((__nm_btos(t_449.clone())) as u64)).wrapping_add(((__nm_btos(t_450.clone())) as u64));
if ((((((__nm_sbound(&*(t_448.clone()), ((__nm_btos(t_449.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_448.clone()), t_452)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_453 = __nm_sslice(&*(t_448), ((__nm_btos(t_449)) as u64), ((__nm_btos(t_450)) as u64));
t_454 = Big::S(1i64);
t_455 = Big::S(36i64);
t_456 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_454.clone(), Big::S(0i64))) | (((__nm_blt(t_455.clone(), Big::S(0i64))) | (((__nm_blt(t_456.clone(), t_454.clone())) | (__nm_blt(__nm_bsub(t_456.clone(), t_454.clone()), t_455.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_457 = (((__nm_btos(t_454.clone())) as u64)).wrapping_add(((__nm_btos(t_455.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_454.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_457)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_458 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_454)) as u64), ((__nm_btos(t_455)) as u64));
t_459 = Big::S(9i64);
t_460 = Big::S(4i64);
t_461 = __nm_bofu(((__nm_sblen(&*(t_458.clone()))) as u128));
if (((__nm_blt(t_459.clone(), Big::S(0i64))) | (((__nm_blt(t_460.clone(), Big::S(0i64))) | (((__nm_blt(t_461.clone(), t_459.clone())) | (__nm_blt(__nm_bsub(t_461.clone(), t_459.clone()), t_460.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_462 = (((__nm_btos(t_459.clone())) as u64)).wrapping_add(((__nm_btos(t_460.clone())) as u64));
if ((((((__nm_sbound(&*(t_458.clone()), ((__nm_btos(t_459.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_458.clone()), t_462)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_463 = __nm_sslice(&*(t_458), ((__nm_btos(t_459)) as u64), ((__nm_btos(t_460)) as u64));
t_464 = __nm_cat(&*(t_453), &*(t_463));
t_465 = Big::S(1i64);
t_466 = Big::S(36i64);
t_467 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_465.clone(), Big::S(0i64))) | (((__nm_blt(t_466.clone(), Big::S(0i64))) | (((__nm_blt(t_467.clone(), t_465.clone())) | (__nm_blt(__nm_bsub(t_467.clone(), t_465.clone()), t_466.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_468 = (((__nm_btos(t_465.clone())) as u64)).wrapping_add(((__nm_btos(t_466.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_465.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_468)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_469 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_465)) as u64), ((__nm_btos(t_466)) as u64));
t_470 = Big::S(14i64);
t_471 = Big::S(4i64);
t_472 = __nm_bofu(((__nm_sblen(&*(t_469.clone()))) as u128));
if (((__nm_blt(t_470.clone(), Big::S(0i64))) | (((__nm_blt(t_471.clone(), Big::S(0i64))) | (((__nm_blt(t_472.clone(), t_470.clone())) | (__nm_blt(__nm_bsub(t_472.clone(), t_470.clone()), t_471.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_473 = (((__nm_btos(t_470.clone())) as u64)).wrapping_add(((__nm_btos(t_471.clone())) as u64));
if ((((((__nm_sbound(&*(t_469.clone()), ((__nm_btos(t_470.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_469.clone()), t_473)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_474 = __nm_sslice(&*(t_469), ((__nm_btos(t_470)) as u64), ((__nm_btos(t_471)) as u64));
t_475 = __nm_cat(&*(t_464), &*(t_474));
t_476 = Big::S(1i64);
t_477 = Big::S(36i64);
t_478 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_476.clone(), Big::S(0i64))) | (((__nm_blt(t_477.clone(), Big::S(0i64))) | (((__nm_blt(t_478.clone(), t_476.clone())) | (__nm_blt(__nm_bsub(t_478.clone(), t_476.clone()), t_477.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_479 = (((__nm_btos(t_476.clone())) as u64)).wrapping_add(((__nm_btos(t_477.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_476.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_479)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_480 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_476)) as u64), ((__nm_btos(t_477)) as u64));
t_481 = Big::S(19i64);
t_482 = Big::S(4i64);
t_483 = __nm_bofu(((__nm_sblen(&*(t_480.clone()))) as u128));
if (((__nm_blt(t_481.clone(), Big::S(0i64))) | (((__nm_blt(t_482.clone(), Big::S(0i64))) | (((__nm_blt(t_483.clone(), t_481.clone())) | (__nm_blt(__nm_bsub(t_483.clone(), t_481.clone()), t_482.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_484 = (((__nm_btos(t_481.clone())) as u64)).wrapping_add(((__nm_btos(t_482.clone())) as u64));
if ((((((__nm_sbound(&*(t_480.clone()), ((__nm_btos(t_481.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_480.clone()), t_484)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_485 = __nm_sslice(&*(t_480), ((__nm_btos(t_481)) as u64), ((__nm_btos(t_482)) as u64));
t_486 = __nm_cat(&*(t_475), &*(t_485));
t_487 = Big::S(1i64);
t_488 = Big::S(36i64);
t_489 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_487.clone(), Big::S(0i64))) | (((__nm_blt(t_488.clone(), Big::S(0i64))) | (((__nm_blt(t_489.clone(), t_487.clone())) | (__nm_blt(__nm_bsub(t_489.clone(), t_487.clone()), t_488.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_490 = (((__nm_btos(t_487.clone())) as u64)).wrapping_add(((__nm_btos(t_488.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_487.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_490)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_491 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_487)) as u64), ((__nm_btos(t_488)) as u64));
t_492 = Big::S(24i64);
t_493 = Big::S(12i64);
t_494 = __nm_bofu(((__nm_sblen(&*(t_491.clone()))) as u128));
if (((__nm_blt(t_492.clone(), Big::S(0i64))) | (((__nm_blt(t_493.clone(), Big::S(0i64))) | (((__nm_blt(t_494.clone(), t_492.clone())) | (__nm_blt(__nm_bsub(t_494.clone(), t_492.clone()), t_493.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_495 = (((__nm_btos(t_492.clone())) as u64)).wrapping_add(((__nm_btos(t_493.clone())) as u64));
if ((((((__nm_sbound(&*(t_491.clone()), ((__nm_btos(t_492.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_491.clone()), t_495)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_496 = __nm_sslice(&*(t_491), ((__nm_btos(t_492)) as u64), ((__nm_btos(t_493)) as u64));
t_497 = __nm_cat(&*(t_486), &*(t_496));
t_498 = k_std_str_bytes_33c0a508(t_497);
t_499 = k_std_array_all_2c953a97_u(t_443, t_498);
if (t_499) != 0 {
t_500 = Big::S(1i64);
t_501 = Big::S(36i64);
t_502 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_500.clone(), Big::S(0i64))) | (((__nm_blt(t_501.clone(), Big::S(0i64))) | (((__nm_blt(t_502.clone(), t_500.clone())) | (__nm_blt(__nm_bsub(t_502.clone(), t_500.clone()), t_501.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_503 = (((__nm_btos(t_500.clone())) as u64)).wrapping_add(((__nm_btos(t_501.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_500.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_503)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_504 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_500)) as u64), ((__nm_btos(t_501)) as u64));
t_505 = Big::S(0i64);
t_506 = Big::S(8i64);
t_507 = __nm_bofu(((__nm_sblen(&*(t_504.clone()))) as u128));
if (((__nm_blt(t_505.clone(), Big::S(0i64))) | (((__nm_blt(t_506.clone(), Big::S(0i64))) | (((__nm_blt(t_507.clone(), t_505.clone())) | (__nm_blt(__nm_bsub(t_507.clone(), t_505.clone()), t_506.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_508 = (((__nm_btos(t_505.clone())) as u64)).wrapping_add(((__nm_btos(t_506.clone())) as u64));
if ((((((__nm_sbound(&*(t_504.clone()), ((__nm_btos(t_505.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_504.clone()), t_508)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_509 = __nm_sslice(&*(t_504), ((__nm_btos(t_505)) as u64), ((__nm_btos(t_506)) as u64));
t_510 = Big::S(1i64);
t_511 = Big::S(36i64);
t_512 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_510.clone(), Big::S(0i64))) | (((__nm_blt(t_511.clone(), Big::S(0i64))) | (((__nm_blt(t_512.clone(), t_510.clone())) | (__nm_blt(__nm_bsub(t_512.clone(), t_510.clone()), t_511.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_513 = (((__nm_btos(t_510.clone())) as u64)).wrapping_add(((__nm_btos(t_511.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_510.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_513)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_514 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_510)) as u64), ((__nm_btos(t_511)) as u64));
t_515 = Big::S(9i64);
t_516 = Big::S(4i64);
t_517 = __nm_bofu(((__nm_sblen(&*(t_514.clone()))) as u128));
if (((__nm_blt(t_515.clone(), Big::S(0i64))) | (((__nm_blt(t_516.clone(), Big::S(0i64))) | (((__nm_blt(t_517.clone(), t_515.clone())) | (__nm_blt(__nm_bsub(t_517.clone(), t_515.clone()), t_516.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_518 = (((__nm_btos(t_515.clone())) as u64)).wrapping_add(((__nm_btos(t_516.clone())) as u64));
if ((((((__nm_sbound(&*(t_514.clone()), ((__nm_btos(t_515.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_514.clone()), t_518)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_519 = __nm_sslice(&*(t_514), ((__nm_btos(t_515)) as u64), ((__nm_btos(t_516)) as u64));
t_520 = __nm_cat(&*(t_509), &*(t_519));
t_521 = Big::S(1i64);
t_522 = Big::S(36i64);
t_523 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_521.clone(), Big::S(0i64))) | (((__nm_blt(t_522.clone(), Big::S(0i64))) | (((__nm_blt(t_523.clone(), t_521.clone())) | (__nm_blt(__nm_bsub(t_523.clone(), t_521.clone()), t_522.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_524 = (((__nm_btos(t_521.clone())) as u64)).wrapping_add(((__nm_btos(t_522.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_521.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_524)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_525 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_521)) as u64), ((__nm_btos(t_522)) as u64));
t_526 = Big::S(14i64);
t_527 = Big::S(4i64);
t_528 = __nm_bofu(((__nm_sblen(&*(t_525.clone()))) as u128));
if (((__nm_blt(t_526.clone(), Big::S(0i64))) | (((__nm_blt(t_527.clone(), Big::S(0i64))) | (((__nm_blt(t_528.clone(), t_526.clone())) | (__nm_blt(__nm_bsub(t_528.clone(), t_526.clone()), t_527.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_529 = (((__nm_btos(t_526.clone())) as u64)).wrapping_add(((__nm_btos(t_527.clone())) as u64));
if ((((((__nm_sbound(&*(t_525.clone()), ((__nm_btos(t_526.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_525.clone()), t_529)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_530 = __nm_sslice(&*(t_525), ((__nm_btos(t_526)) as u64), ((__nm_btos(t_527)) as u64));
t_531 = __nm_cat(&*(t_520), &*(t_530));
t_532 = Big::S(1i64);
t_533 = Big::S(36i64);
t_534 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_532.clone(), Big::S(0i64))) | (((__nm_blt(t_533.clone(), Big::S(0i64))) | (((__nm_blt(t_534.clone(), t_532.clone())) | (__nm_blt(__nm_bsub(t_534.clone(), t_532.clone()), t_533.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_535 = (((__nm_btos(t_532.clone())) as u64)).wrapping_add(((__nm_btos(t_533.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_532.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_535)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_536 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_532)) as u64), ((__nm_btos(t_533)) as u64));
t_537 = Big::S(19i64);
t_538 = Big::S(4i64);
t_539 = __nm_bofu(((__nm_sblen(&*(t_536.clone()))) as u128));
if (((__nm_blt(t_537.clone(), Big::S(0i64))) | (((__nm_blt(t_538.clone(), Big::S(0i64))) | (((__nm_blt(t_539.clone(), t_537.clone())) | (__nm_blt(__nm_bsub(t_539.clone(), t_537.clone()), t_538.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_540 = (((__nm_btos(t_537.clone())) as u64)).wrapping_add(((__nm_btos(t_538.clone())) as u64));
if ((((((__nm_sbound(&*(t_536.clone()), ((__nm_btos(t_537.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_536.clone()), t_540)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_541 = __nm_sslice(&*(t_536), ((__nm_btos(t_537)) as u64), ((__nm_btos(t_538)) as u64));
t_542 = __nm_cat(&*(t_531), &*(t_541));
t_543 = Big::S(1i64);
t_544 = Big::S(36i64);
t_545 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_543.clone(), Big::S(0i64))) | (((__nm_blt(t_544.clone(), Big::S(0i64))) | (((__nm_blt(t_545.clone(), t_543.clone())) | (__nm_blt(__nm_bsub(t_545.clone(), t_543.clone()), t_544.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_546 = (((__nm_btos(t_543.clone())) as u64)).wrapping_add(((__nm_btos(t_544.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_543.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_546)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_547 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_543)) as u64), ((__nm_btos(t_544)) as u64));
t_548 = Big::S(24i64);
t_549 = Big::S(12i64);
t_550 = __nm_bofu(((__nm_sblen(&*(t_547.clone()))) as u128));
if (((__nm_blt(t_548.clone(), Big::S(0i64))) | (((__nm_blt(t_549.clone(), Big::S(0i64))) | (((__nm_blt(t_550.clone(), t_548.clone())) | (__nm_blt(__nm_bsub(t_550.clone(), t_548.clone()), t_549.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_551 = (((__nm_btos(t_548.clone())) as u64)).wrapping_add(((__nm_btos(t_549.clone())) as u64));
if ((((((__nm_sbound(&*(t_547.clone()), ((__nm_btos(t_548.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_547.clone()), t_551)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_552 = __nm_sslice(&*(t_547), ((__nm_btos(t_548)) as u64), ((__nm_btos(t_549)) as u64));
t_553 = __nm_cat(&*(t_542), &*(t_552));
t_554 = k_std_str_lower_ascii_e68674d5(t_553);
t_555 = Big::S(0i64);
t_556 = Big::S(8i64);
t_557 = __nm_bofu(((__nm_sblen(&*(t_554.clone()))) as u128));
if (((__nm_blt(t_555.clone(), Big::S(0i64))) | (((__nm_blt(t_556.clone(), Big::S(0i64))) | (((__nm_blt(t_557.clone(), t_555.clone())) | (__nm_blt(__nm_bsub(t_557.clone(), t_555.clone()), t_556.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_558 = (((__nm_btos(t_555.clone())) as u64)).wrapping_add(((__nm_btos(t_556.clone())) as u64));
if ((((((__nm_sbound(&*(t_554.clone()), ((__nm_btos(t_555.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_554.clone()), t_558)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_559 = __nm_sslice(&*(t_554), ((__nm_btos(t_555)) as u64), ((__nm_btos(t_556)) as u64));
t_560 = __nm_cat(&*(t_559), &*(Arc::<str>::from("-")));
t_561 = Big::S(1i64);
t_562 = Big::S(36i64);
t_563 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_561.clone(), Big::S(0i64))) | (((__nm_blt(t_562.clone(), Big::S(0i64))) | (((__nm_blt(t_563.clone(), t_561.clone())) | (__nm_blt(__nm_bsub(t_563.clone(), t_561.clone()), t_562.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_564 = (((__nm_btos(t_561.clone())) as u64)).wrapping_add(((__nm_btos(t_562.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_561.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_564)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_565 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_561)) as u64), ((__nm_btos(t_562)) as u64));
t_566 = Big::S(0i64);
t_567 = Big::S(8i64);
t_568 = __nm_bofu(((__nm_sblen(&*(t_565.clone()))) as u128));
if (((__nm_blt(t_566.clone(), Big::S(0i64))) | (((__nm_blt(t_567.clone(), Big::S(0i64))) | (((__nm_blt(t_568.clone(), t_566.clone())) | (__nm_blt(__nm_bsub(t_568.clone(), t_566.clone()), t_567.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_569 = (((__nm_btos(t_566.clone())) as u64)).wrapping_add(((__nm_btos(t_567.clone())) as u64));
if ((((((__nm_sbound(&*(t_565.clone()), ((__nm_btos(t_566.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_565.clone()), t_569)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_570 = __nm_sslice(&*(t_565), ((__nm_btos(t_566)) as u64), ((__nm_btos(t_567)) as u64));
t_571 = Big::S(1i64);
t_572 = Big::S(36i64);
t_573 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_571.clone(), Big::S(0i64))) | (((__nm_blt(t_572.clone(), Big::S(0i64))) | (((__nm_blt(t_573.clone(), t_571.clone())) | (__nm_blt(__nm_bsub(t_573.clone(), t_571.clone()), t_572.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_574 = (((__nm_btos(t_571.clone())) as u64)).wrapping_add(((__nm_btos(t_572.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_571.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_574)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_575 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_571)) as u64), ((__nm_btos(t_572)) as u64));
t_576 = Big::S(9i64);
t_577 = Big::S(4i64);
t_578 = __nm_bofu(((__nm_sblen(&*(t_575.clone()))) as u128));
if (((__nm_blt(t_576.clone(), Big::S(0i64))) | (((__nm_blt(t_577.clone(), Big::S(0i64))) | (((__nm_blt(t_578.clone(), t_576.clone())) | (__nm_blt(__nm_bsub(t_578.clone(), t_576.clone()), t_577.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_579 = (((__nm_btos(t_576.clone())) as u64)).wrapping_add(((__nm_btos(t_577.clone())) as u64));
if ((((((__nm_sbound(&*(t_575.clone()), ((__nm_btos(t_576.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_575.clone()), t_579)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_580 = __nm_sslice(&*(t_575), ((__nm_btos(t_576)) as u64), ((__nm_btos(t_577)) as u64));
t_581 = __nm_cat(&*(t_570), &*(t_580));
t_582 = Big::S(1i64);
t_583 = Big::S(36i64);
t_584 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_582.clone(), Big::S(0i64))) | (((__nm_blt(t_583.clone(), Big::S(0i64))) | (((__nm_blt(t_584.clone(), t_582.clone())) | (__nm_blt(__nm_bsub(t_584.clone(), t_582.clone()), t_583.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_585 = (((__nm_btos(t_582.clone())) as u64)).wrapping_add(((__nm_btos(t_583.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_582.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_585)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_586 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_582)) as u64), ((__nm_btos(t_583)) as u64));
t_587 = Big::S(14i64);
t_588 = Big::S(4i64);
t_589 = __nm_bofu(((__nm_sblen(&*(t_586.clone()))) as u128));
if (((__nm_blt(t_587.clone(), Big::S(0i64))) | (((__nm_blt(t_588.clone(), Big::S(0i64))) | (((__nm_blt(t_589.clone(), t_587.clone())) | (__nm_blt(__nm_bsub(t_589.clone(), t_587.clone()), t_588.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_590 = (((__nm_btos(t_587.clone())) as u64)).wrapping_add(((__nm_btos(t_588.clone())) as u64));
if ((((((__nm_sbound(&*(t_586.clone()), ((__nm_btos(t_587.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_586.clone()), t_590)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_591 = __nm_sslice(&*(t_586), ((__nm_btos(t_587)) as u64), ((__nm_btos(t_588)) as u64));
t_592 = __nm_cat(&*(t_581), &*(t_591));
t_593 = Big::S(1i64);
t_594 = Big::S(36i64);
t_595 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_593.clone(), Big::S(0i64))) | (((__nm_blt(t_594.clone(), Big::S(0i64))) | (((__nm_blt(t_595.clone(), t_593.clone())) | (__nm_blt(__nm_bsub(t_595.clone(), t_593.clone()), t_594.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_596 = (((__nm_btos(t_593.clone())) as u64)).wrapping_add(((__nm_btos(t_594.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_593.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_596)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_597 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_593)) as u64), ((__nm_btos(t_594)) as u64));
t_598 = Big::S(19i64);
t_599 = Big::S(4i64);
t_600 = __nm_bofu(((__nm_sblen(&*(t_597.clone()))) as u128));
if (((__nm_blt(t_598.clone(), Big::S(0i64))) | (((__nm_blt(t_599.clone(), Big::S(0i64))) | (((__nm_blt(t_600.clone(), t_598.clone())) | (__nm_blt(__nm_bsub(t_600.clone(), t_598.clone()), t_599.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_601 = (((__nm_btos(t_598.clone())) as u64)).wrapping_add(((__nm_btos(t_599.clone())) as u64));
if ((((((__nm_sbound(&*(t_597.clone()), ((__nm_btos(t_598.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_597.clone()), t_601)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_602 = __nm_sslice(&*(t_597), ((__nm_btos(t_598)) as u64), ((__nm_btos(t_599)) as u64));
t_603 = __nm_cat(&*(t_592), &*(t_602));
t_604 = Big::S(1i64);
t_605 = Big::S(36i64);
t_606 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_604.clone(), Big::S(0i64))) | (((__nm_blt(t_605.clone(), Big::S(0i64))) | (((__nm_blt(t_606.clone(), t_604.clone())) | (__nm_blt(__nm_bsub(t_606.clone(), t_604.clone()), t_605.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_607 = (((__nm_btos(t_604.clone())) as u64)).wrapping_add(((__nm_btos(t_605.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_604.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_607)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_608 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_604)) as u64), ((__nm_btos(t_605)) as u64));
t_609 = Big::S(24i64);
t_610 = Big::S(12i64);
t_611 = __nm_bofu(((__nm_sblen(&*(t_608.clone()))) as u128));
if (((__nm_blt(t_609.clone(), Big::S(0i64))) | (((__nm_blt(t_610.clone(), Big::S(0i64))) | (((__nm_blt(t_611.clone(), t_609.clone())) | (__nm_blt(__nm_bsub(t_611.clone(), t_609.clone()), t_610.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_612 = (((__nm_btos(t_609.clone())) as u64)).wrapping_add(((__nm_btos(t_610.clone())) as u64));
if ((((((__nm_sbound(&*(t_608.clone()), ((__nm_btos(t_609.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_608.clone()), t_612)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_613 = __nm_sslice(&*(t_608), ((__nm_btos(t_609)) as u64), ((__nm_btos(t_610)) as u64));
t_614 = __nm_cat(&*(t_603), &*(t_613));
t_615 = k_std_str_lower_ascii_e68674d5(t_614);
t_616 = Big::S(8i64);
t_617 = Big::S(4i64);
t_618 = __nm_bofu(((__nm_sblen(&*(t_615.clone()))) as u128));
if (((__nm_blt(t_616.clone(), Big::S(0i64))) | (((__nm_blt(t_617.clone(), Big::S(0i64))) | (((__nm_blt(t_618.clone(), t_616.clone())) | (__nm_blt(__nm_bsub(t_618.clone(), t_616.clone()), t_617.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_619 = (((__nm_btos(t_616.clone())) as u64)).wrapping_add(((__nm_btos(t_617.clone())) as u64));
if ((((((__nm_sbound(&*(t_615.clone()), ((__nm_btos(t_616.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_615.clone()), t_619)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_620 = __nm_sslice(&*(t_615), ((__nm_btos(t_616)) as u64), ((__nm_btos(t_617)) as u64));
t_621 = __nm_cat(&*(t_560), &*(t_620));
t_622 = __nm_cat(&*(t_621), &*(Arc::<str>::from("-")));
t_623 = Big::S(1i64);
t_624 = Big::S(36i64);
t_625 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_623.clone(), Big::S(0i64))) | (((__nm_blt(t_624.clone(), Big::S(0i64))) | (((__nm_blt(t_625.clone(), t_623.clone())) | (__nm_blt(__nm_bsub(t_625.clone(), t_623.clone()), t_624.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_626 = (((__nm_btos(t_623.clone())) as u64)).wrapping_add(((__nm_btos(t_624.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_623.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_626)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_627 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_623)) as u64), ((__nm_btos(t_624)) as u64));
t_628 = Big::S(0i64);
t_629 = Big::S(8i64);
t_630 = __nm_bofu(((__nm_sblen(&*(t_627.clone()))) as u128));
if (((__nm_blt(t_628.clone(), Big::S(0i64))) | (((__nm_blt(t_629.clone(), Big::S(0i64))) | (((__nm_blt(t_630.clone(), t_628.clone())) | (__nm_blt(__nm_bsub(t_630.clone(), t_628.clone()), t_629.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_631 = (((__nm_btos(t_628.clone())) as u64)).wrapping_add(((__nm_btos(t_629.clone())) as u64));
if ((((((__nm_sbound(&*(t_627.clone()), ((__nm_btos(t_628.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_627.clone()), t_631)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_632 = __nm_sslice(&*(t_627), ((__nm_btos(t_628)) as u64), ((__nm_btos(t_629)) as u64));
t_633 = Big::S(1i64);
t_634 = Big::S(36i64);
t_635 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_633.clone(), Big::S(0i64))) | (((__nm_blt(t_634.clone(), Big::S(0i64))) | (((__nm_blt(t_635.clone(), t_633.clone())) | (__nm_blt(__nm_bsub(t_635.clone(), t_633.clone()), t_634.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_636 = (((__nm_btos(t_633.clone())) as u64)).wrapping_add(((__nm_btos(t_634.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_633.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_636)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_637 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_633)) as u64), ((__nm_btos(t_634)) as u64));
t_638 = Big::S(9i64);
t_639 = Big::S(4i64);
t_640 = __nm_bofu(((__nm_sblen(&*(t_637.clone()))) as u128));
if (((__nm_blt(t_638.clone(), Big::S(0i64))) | (((__nm_blt(t_639.clone(), Big::S(0i64))) | (((__nm_blt(t_640.clone(), t_638.clone())) | (__nm_blt(__nm_bsub(t_640.clone(), t_638.clone()), t_639.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_641 = (((__nm_btos(t_638.clone())) as u64)).wrapping_add(((__nm_btos(t_639.clone())) as u64));
if ((((((__nm_sbound(&*(t_637.clone()), ((__nm_btos(t_638.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_637.clone()), t_641)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_642 = __nm_sslice(&*(t_637), ((__nm_btos(t_638)) as u64), ((__nm_btos(t_639)) as u64));
t_643 = __nm_cat(&*(t_632), &*(t_642));
t_644 = Big::S(1i64);
t_645 = Big::S(36i64);
t_646 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_644.clone(), Big::S(0i64))) | (((__nm_blt(t_645.clone(), Big::S(0i64))) | (((__nm_blt(t_646.clone(), t_644.clone())) | (__nm_blt(__nm_bsub(t_646.clone(), t_644.clone()), t_645.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_647 = (((__nm_btos(t_644.clone())) as u64)).wrapping_add(((__nm_btos(t_645.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_644.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_647)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_648 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_644)) as u64), ((__nm_btos(t_645)) as u64));
t_649 = Big::S(14i64);
t_650 = Big::S(4i64);
t_651 = __nm_bofu(((__nm_sblen(&*(t_648.clone()))) as u128));
if (((__nm_blt(t_649.clone(), Big::S(0i64))) | (((__nm_blt(t_650.clone(), Big::S(0i64))) | (((__nm_blt(t_651.clone(), t_649.clone())) | (__nm_blt(__nm_bsub(t_651.clone(), t_649.clone()), t_650.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_652 = (((__nm_btos(t_649.clone())) as u64)).wrapping_add(((__nm_btos(t_650.clone())) as u64));
if ((((((__nm_sbound(&*(t_648.clone()), ((__nm_btos(t_649.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_648.clone()), t_652)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_653 = __nm_sslice(&*(t_648), ((__nm_btos(t_649)) as u64), ((__nm_btos(t_650)) as u64));
t_654 = __nm_cat(&*(t_643), &*(t_653));
t_655 = Big::S(1i64);
t_656 = Big::S(36i64);
t_657 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_655.clone(), Big::S(0i64))) | (((__nm_blt(t_656.clone(), Big::S(0i64))) | (((__nm_blt(t_657.clone(), t_655.clone())) | (__nm_blt(__nm_bsub(t_657.clone(), t_655.clone()), t_656.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_658 = (((__nm_btos(t_655.clone())) as u64)).wrapping_add(((__nm_btos(t_656.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_655.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_658)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_659 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_655)) as u64), ((__nm_btos(t_656)) as u64));
t_660 = Big::S(19i64);
t_661 = Big::S(4i64);
t_662 = __nm_bofu(((__nm_sblen(&*(t_659.clone()))) as u128));
if (((__nm_blt(t_660.clone(), Big::S(0i64))) | (((__nm_blt(t_661.clone(), Big::S(0i64))) | (((__nm_blt(t_662.clone(), t_660.clone())) | (__nm_blt(__nm_bsub(t_662.clone(), t_660.clone()), t_661.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_663 = (((__nm_btos(t_660.clone())) as u64)).wrapping_add(((__nm_btos(t_661.clone())) as u64));
if ((((((__nm_sbound(&*(t_659.clone()), ((__nm_btos(t_660.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_659.clone()), t_663)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_664 = __nm_sslice(&*(t_659), ((__nm_btos(t_660)) as u64), ((__nm_btos(t_661)) as u64));
t_665 = __nm_cat(&*(t_654), &*(t_664));
t_666 = Big::S(1i64);
t_667 = Big::S(36i64);
t_668 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_666.clone(), Big::S(0i64))) | (((__nm_blt(t_667.clone(), Big::S(0i64))) | (((__nm_blt(t_668.clone(), t_666.clone())) | (__nm_blt(__nm_bsub(t_668.clone(), t_666.clone()), t_667.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_669 = (((__nm_btos(t_666.clone())) as u64)).wrapping_add(((__nm_btos(t_667.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_666.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_669)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_670 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_666)) as u64), ((__nm_btos(t_667)) as u64));
t_671 = Big::S(24i64);
t_672 = Big::S(12i64);
t_673 = __nm_bofu(((__nm_sblen(&*(t_670.clone()))) as u128));
if (((__nm_blt(t_671.clone(), Big::S(0i64))) | (((__nm_blt(t_672.clone(), Big::S(0i64))) | (((__nm_blt(t_673.clone(), t_671.clone())) | (__nm_blt(__nm_bsub(t_673.clone(), t_671.clone()), t_672.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_674 = (((__nm_btos(t_671.clone())) as u64)).wrapping_add(((__nm_btos(t_672.clone())) as u64));
if ((((((__nm_sbound(&*(t_670.clone()), ((__nm_btos(t_671.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_670.clone()), t_674)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_675 = __nm_sslice(&*(t_670), ((__nm_btos(t_671)) as u64), ((__nm_btos(t_672)) as u64));
t_676 = __nm_cat(&*(t_665), &*(t_675));
t_677 = k_std_str_lower_ascii_e68674d5(t_676);
t_678 = Big::S(12i64);
t_679 = Big::S(4i64);
t_680 = __nm_bofu(((__nm_sblen(&*(t_677.clone()))) as u128));
if (((__nm_blt(t_678.clone(), Big::S(0i64))) | (((__nm_blt(t_679.clone(), Big::S(0i64))) | (((__nm_blt(t_680.clone(), t_678.clone())) | (__nm_blt(__nm_bsub(t_680.clone(), t_678.clone()), t_679.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_681 = (((__nm_btos(t_678.clone())) as u64)).wrapping_add(((__nm_btos(t_679.clone())) as u64));
if ((((((__nm_sbound(&*(t_677.clone()), ((__nm_btos(t_678.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_677.clone()), t_681)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_682 = __nm_sslice(&*(t_677), ((__nm_btos(t_678)) as u64), ((__nm_btos(t_679)) as u64));
t_683 = __nm_cat(&*(t_622), &*(t_682));
t_684 = __nm_cat(&*(t_683), &*(Arc::<str>::from("-")));
t_685 = Big::S(1i64);
t_686 = Big::S(36i64);
t_687 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_685.clone(), Big::S(0i64))) | (((__nm_blt(t_686.clone(), Big::S(0i64))) | (((__nm_blt(t_687.clone(), t_685.clone())) | (__nm_blt(__nm_bsub(t_687.clone(), t_685.clone()), t_686.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_688 = (((__nm_btos(t_685.clone())) as u64)).wrapping_add(((__nm_btos(t_686.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_685.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_688)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_689 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_685)) as u64), ((__nm_btos(t_686)) as u64));
t_690 = Big::S(0i64);
t_691 = Big::S(8i64);
t_692 = __nm_bofu(((__nm_sblen(&*(t_689.clone()))) as u128));
if (((__nm_blt(t_690.clone(), Big::S(0i64))) | (((__nm_blt(t_691.clone(), Big::S(0i64))) | (((__nm_blt(t_692.clone(), t_690.clone())) | (__nm_blt(__nm_bsub(t_692.clone(), t_690.clone()), t_691.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_693 = (((__nm_btos(t_690.clone())) as u64)).wrapping_add(((__nm_btos(t_691.clone())) as u64));
if ((((((__nm_sbound(&*(t_689.clone()), ((__nm_btos(t_690.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_689.clone()), t_693)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_694 = __nm_sslice(&*(t_689), ((__nm_btos(t_690)) as u64), ((__nm_btos(t_691)) as u64));
t_695 = Big::S(1i64);
t_696 = Big::S(36i64);
t_697 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_695.clone(), Big::S(0i64))) | (((__nm_blt(t_696.clone(), Big::S(0i64))) | (((__nm_blt(t_697.clone(), t_695.clone())) | (__nm_blt(__nm_bsub(t_697.clone(), t_695.clone()), t_696.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_698 = (((__nm_btos(t_695.clone())) as u64)).wrapping_add(((__nm_btos(t_696.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_695.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_698)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_699 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_695)) as u64), ((__nm_btos(t_696)) as u64));
t_700 = Big::S(9i64);
t_701 = Big::S(4i64);
t_702 = __nm_bofu(((__nm_sblen(&*(t_699.clone()))) as u128));
if (((__nm_blt(t_700.clone(), Big::S(0i64))) | (((__nm_blt(t_701.clone(), Big::S(0i64))) | (((__nm_blt(t_702.clone(), t_700.clone())) | (__nm_blt(__nm_bsub(t_702.clone(), t_700.clone()), t_701.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_703 = (((__nm_btos(t_700.clone())) as u64)).wrapping_add(((__nm_btos(t_701.clone())) as u64));
if ((((((__nm_sbound(&*(t_699.clone()), ((__nm_btos(t_700.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_699.clone()), t_703)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_704 = __nm_sslice(&*(t_699), ((__nm_btos(t_700)) as u64), ((__nm_btos(t_701)) as u64));
t_705 = __nm_cat(&*(t_694), &*(t_704));
t_706 = Big::S(1i64);
t_707 = Big::S(36i64);
t_708 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_706.clone(), Big::S(0i64))) | (((__nm_blt(t_707.clone(), Big::S(0i64))) | (((__nm_blt(t_708.clone(), t_706.clone())) | (__nm_blt(__nm_bsub(t_708.clone(), t_706.clone()), t_707.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_709 = (((__nm_btos(t_706.clone())) as u64)).wrapping_add(((__nm_btos(t_707.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_706.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_709)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_710 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_706)) as u64), ((__nm_btos(t_707)) as u64));
t_711 = Big::S(14i64);
t_712 = Big::S(4i64);
t_713 = __nm_bofu(((__nm_sblen(&*(t_710.clone()))) as u128));
if (((__nm_blt(t_711.clone(), Big::S(0i64))) | (((__nm_blt(t_712.clone(), Big::S(0i64))) | (((__nm_blt(t_713.clone(), t_711.clone())) | (__nm_blt(__nm_bsub(t_713.clone(), t_711.clone()), t_712.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_714 = (((__nm_btos(t_711.clone())) as u64)).wrapping_add(((__nm_btos(t_712.clone())) as u64));
if ((((((__nm_sbound(&*(t_710.clone()), ((__nm_btos(t_711.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_710.clone()), t_714)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_715 = __nm_sslice(&*(t_710), ((__nm_btos(t_711)) as u64), ((__nm_btos(t_712)) as u64));
t_716 = __nm_cat(&*(t_705), &*(t_715));
t_717 = Big::S(1i64);
t_718 = Big::S(36i64);
t_719 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_717.clone(), Big::S(0i64))) | (((__nm_blt(t_718.clone(), Big::S(0i64))) | (((__nm_blt(t_719.clone(), t_717.clone())) | (__nm_blt(__nm_bsub(t_719.clone(), t_717.clone()), t_718.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_720 = (((__nm_btos(t_717.clone())) as u64)).wrapping_add(((__nm_btos(t_718.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_717.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_720)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_721 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_717)) as u64), ((__nm_btos(t_718)) as u64));
t_722 = Big::S(19i64);
t_723 = Big::S(4i64);
t_724 = __nm_bofu(((__nm_sblen(&*(t_721.clone()))) as u128));
if (((__nm_blt(t_722.clone(), Big::S(0i64))) | (((__nm_blt(t_723.clone(), Big::S(0i64))) | (((__nm_blt(t_724.clone(), t_722.clone())) | (__nm_blt(__nm_bsub(t_724.clone(), t_722.clone()), t_723.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_725 = (((__nm_btos(t_722.clone())) as u64)).wrapping_add(((__nm_btos(t_723.clone())) as u64));
if ((((((__nm_sbound(&*(t_721.clone()), ((__nm_btos(t_722.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_721.clone()), t_725)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_726 = __nm_sslice(&*(t_721), ((__nm_btos(t_722)) as u64), ((__nm_btos(t_723)) as u64));
t_727 = __nm_cat(&*(t_716), &*(t_726));
t_728 = Big::S(1i64);
t_729 = Big::S(36i64);
t_730 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_728.clone(), Big::S(0i64))) | (((__nm_blt(t_729.clone(), Big::S(0i64))) | (((__nm_blt(t_730.clone(), t_728.clone())) | (__nm_blt(__nm_bsub(t_730.clone(), t_728.clone()), t_729.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_731 = (((__nm_btos(t_728.clone())) as u64)).wrapping_add(((__nm_btos(t_729.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_728.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_731)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_732 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_728)) as u64), ((__nm_btos(t_729)) as u64));
t_733 = Big::S(24i64);
t_734 = Big::S(12i64);
t_735 = __nm_bofu(((__nm_sblen(&*(t_732.clone()))) as u128));
if (((__nm_blt(t_733.clone(), Big::S(0i64))) | (((__nm_blt(t_734.clone(), Big::S(0i64))) | (((__nm_blt(t_735.clone(), t_733.clone())) | (__nm_blt(__nm_bsub(t_735.clone(), t_733.clone()), t_734.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_736 = (((__nm_btos(t_733.clone())) as u64)).wrapping_add(((__nm_btos(t_734.clone())) as u64));
if ((((((__nm_sbound(&*(t_732.clone()), ((__nm_btos(t_733.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_732.clone()), t_736)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_737 = __nm_sslice(&*(t_732), ((__nm_btos(t_733)) as u64), ((__nm_btos(t_734)) as u64));
t_738 = __nm_cat(&*(t_727), &*(t_737));
t_739 = k_std_str_lower_ascii_e68674d5(t_738);
t_740 = Big::S(16i64);
t_741 = Big::S(4i64);
t_742 = __nm_bofu(((__nm_sblen(&*(t_739.clone()))) as u128));
if (((__nm_blt(t_740.clone(), Big::S(0i64))) | (((__nm_blt(t_741.clone(), Big::S(0i64))) | (((__nm_blt(t_742.clone(), t_740.clone())) | (__nm_blt(__nm_bsub(t_742.clone(), t_740.clone()), t_741.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_743 = (((__nm_btos(t_740.clone())) as u64)).wrapping_add(((__nm_btos(t_741.clone())) as u64));
if ((((((__nm_sbound(&*(t_739.clone()), ((__nm_btos(t_740.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_739.clone()), t_743)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_744 = __nm_sslice(&*(t_739), ((__nm_btos(t_740)) as u64), ((__nm_btos(t_741)) as u64));
t_745 = __nm_cat(&*(t_684), &*(t_744));
t_746 = __nm_cat(&*(t_745), &*(Arc::<str>::from("-")));
t_747 = Big::S(1i64);
t_748 = Big::S(36i64);
t_749 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_747.clone(), Big::S(0i64))) | (((__nm_blt(t_748.clone(), Big::S(0i64))) | (((__nm_blt(t_749.clone(), t_747.clone())) | (__nm_blt(__nm_bsub(t_749.clone(), t_747.clone()), t_748.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_750 = (((__nm_btos(t_747.clone())) as u64)).wrapping_add(((__nm_btos(t_748.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_747.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_750)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_751 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_747)) as u64), ((__nm_btos(t_748)) as u64));
t_752 = Big::S(0i64);
t_753 = Big::S(8i64);
t_754 = __nm_bofu(((__nm_sblen(&*(t_751.clone()))) as u128));
if (((__nm_blt(t_752.clone(), Big::S(0i64))) | (((__nm_blt(t_753.clone(), Big::S(0i64))) | (((__nm_blt(t_754.clone(), t_752.clone())) | (__nm_blt(__nm_bsub(t_754.clone(), t_752.clone()), t_753.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_755 = (((__nm_btos(t_752.clone())) as u64)).wrapping_add(((__nm_btos(t_753.clone())) as u64));
if ((((((__nm_sbound(&*(t_751.clone()), ((__nm_btos(t_752.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_751.clone()), t_755)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_756 = __nm_sslice(&*(t_751), ((__nm_btos(t_752)) as u64), ((__nm_btos(t_753)) as u64));
t_757 = Big::S(1i64);
t_758 = Big::S(36i64);
t_759 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_757.clone(), Big::S(0i64))) | (((__nm_blt(t_758.clone(), Big::S(0i64))) | (((__nm_blt(t_759.clone(), t_757.clone())) | (__nm_blt(__nm_bsub(t_759.clone(), t_757.clone()), t_758.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_760 = (((__nm_btos(t_757.clone())) as u64)).wrapping_add(((__nm_btos(t_758.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_757.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_760)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_761 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_757)) as u64), ((__nm_btos(t_758)) as u64));
t_762 = Big::S(9i64);
t_763 = Big::S(4i64);
t_764 = __nm_bofu(((__nm_sblen(&*(t_761.clone()))) as u128));
if (((__nm_blt(t_762.clone(), Big::S(0i64))) | (((__nm_blt(t_763.clone(), Big::S(0i64))) | (((__nm_blt(t_764.clone(), t_762.clone())) | (__nm_blt(__nm_bsub(t_764.clone(), t_762.clone()), t_763.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_765 = (((__nm_btos(t_762.clone())) as u64)).wrapping_add(((__nm_btos(t_763.clone())) as u64));
if ((((((__nm_sbound(&*(t_761.clone()), ((__nm_btos(t_762.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_761.clone()), t_765)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_766 = __nm_sslice(&*(t_761), ((__nm_btos(t_762)) as u64), ((__nm_btos(t_763)) as u64));
t_767 = __nm_cat(&*(t_756), &*(t_766));
t_768 = Big::S(1i64);
t_769 = Big::S(36i64);
t_770 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_768.clone(), Big::S(0i64))) | (((__nm_blt(t_769.clone(), Big::S(0i64))) | (((__nm_blt(t_770.clone(), t_768.clone())) | (__nm_blt(__nm_bsub(t_770.clone(), t_768.clone()), t_769.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_771 = (((__nm_btos(t_768.clone())) as u64)).wrapping_add(((__nm_btos(t_769.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_768.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_771)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_772 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_768)) as u64), ((__nm_btos(t_769)) as u64));
t_773 = Big::S(14i64);
t_774 = Big::S(4i64);
t_775 = __nm_bofu(((__nm_sblen(&*(t_772.clone()))) as u128));
if (((__nm_blt(t_773.clone(), Big::S(0i64))) | (((__nm_blt(t_774.clone(), Big::S(0i64))) | (((__nm_blt(t_775.clone(), t_773.clone())) | (__nm_blt(__nm_bsub(t_775.clone(), t_773.clone()), t_774.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_776 = (((__nm_btos(t_773.clone())) as u64)).wrapping_add(((__nm_btos(t_774.clone())) as u64));
if ((((((__nm_sbound(&*(t_772.clone()), ((__nm_btos(t_773.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_772.clone()), t_776)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_777 = __nm_sslice(&*(t_772), ((__nm_btos(t_773)) as u64), ((__nm_btos(t_774)) as u64));
t_778 = __nm_cat(&*(t_767), &*(t_777));
t_779 = Big::S(1i64);
t_780 = Big::S(36i64);
t_781 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_779.clone(), Big::S(0i64))) | (((__nm_blt(t_780.clone(), Big::S(0i64))) | (((__nm_blt(t_781.clone(), t_779.clone())) | (__nm_blt(__nm_bsub(t_781.clone(), t_779.clone()), t_780.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_782 = (((__nm_btos(t_779.clone())) as u64)).wrapping_add(((__nm_btos(t_780.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_779.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_782)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_783 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_779)) as u64), ((__nm_btos(t_780)) as u64));
t_784 = Big::S(19i64);
t_785 = Big::S(4i64);
t_786 = __nm_bofu(((__nm_sblen(&*(t_783.clone()))) as u128));
if (((__nm_blt(t_784.clone(), Big::S(0i64))) | (((__nm_blt(t_785.clone(), Big::S(0i64))) | (((__nm_blt(t_786.clone(), t_784.clone())) | (__nm_blt(__nm_bsub(t_786.clone(), t_784.clone()), t_785.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_787 = (((__nm_btos(t_784.clone())) as u64)).wrapping_add(((__nm_btos(t_785.clone())) as u64));
if ((((((__nm_sbound(&*(t_783.clone()), ((__nm_btos(t_784.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_783.clone()), t_787)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_788 = __nm_sslice(&*(t_783), ((__nm_btos(t_784)) as u64), ((__nm_btos(t_785)) as u64));
t_789 = __nm_cat(&*(t_778), &*(t_788));
t_790 = Big::S(1i64);
t_791 = Big::S(36i64);
t_792 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_790.clone(), Big::S(0i64))) | (((__nm_blt(t_791.clone(), Big::S(0i64))) | (((__nm_blt(t_792.clone(), t_790.clone())) | (__nm_blt(__nm_bsub(t_792.clone(), t_790.clone()), t_791.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_793 = (((__nm_btos(t_790.clone())) as u64)).wrapping_add(((__nm_btos(t_791.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_790.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_793)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_794 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_790)) as u64), ((__nm_btos(t_791)) as u64));
t_795 = Big::S(24i64);
t_796 = Big::S(12i64);
t_797 = __nm_bofu(((__nm_sblen(&*(t_794.clone()))) as u128));
if (((__nm_blt(t_795.clone(), Big::S(0i64))) | (((__nm_blt(t_796.clone(), Big::S(0i64))) | (((__nm_blt(t_797.clone(), t_795.clone())) | (__nm_blt(__nm_bsub(t_797.clone(), t_795.clone()), t_796.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_798 = (((__nm_btos(t_795.clone())) as u64)).wrapping_add(((__nm_btos(t_796.clone())) as u64));
if ((((((__nm_sbound(&*(t_794.clone()), ((__nm_btos(t_795.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_794.clone()), t_798)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_799 = __nm_sslice(&*(t_794), ((__nm_btos(t_795)) as u64), ((__nm_btos(t_796)) as u64));
t_800 = __nm_cat(&*(t_789), &*(t_799));
t_801 = k_std_str_lower_ascii_e68674d5(t_800);
t_802 = Big::S(20i64);
t_803 = Big::S(12i64);
t_804 = __nm_bofu(((__nm_sblen(&*(t_801.clone()))) as u128));
if (((__nm_blt(t_802.clone(), Big::S(0i64))) | (((__nm_blt(t_803.clone(), Big::S(0i64))) | (((__nm_blt(t_804.clone(), t_802.clone())) | (__nm_blt(__nm_bsub(t_804.clone(), t_802.clone()), t_803.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_805 = (((__nm_btos(t_802.clone())) as u64)).wrapping_add(((__nm_btos(t_803.clone())) as u64));
if ((((((__nm_sbound(&*(t_801.clone()), ((__nm_btos(t_802.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_801.clone()), t_805)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_806 = __nm_sslice(&*(t_801), ((__nm_btos(t_802)) as u64), ((__nm_btos(t_803)) as u64));
t_807 = __nm_cat(&*(t_746), &*(t_806));
r_808 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_807)) };
} else {
r_808 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_809 = r_808;
} else {
r_809 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_810 = r_809;
} else {
r_810 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1260 = r_810;
} else {
t_811 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
t_812 = Big::S(45i64);
t_813 = __nm_beq(t_811, t_812);
if (t_813) != 0 {
t_814 = Big::S(0i64);
t_815 = Big::S(9i64);
t_816 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_814.clone(), Big::S(0i64))) | (((__nm_blt(t_815.clone(), Big::S(0i64))) | (((__nm_blt(t_816.clone(), t_814.clone())) | (__nm_blt(__nm_bsub(t_816.clone(), t_814.clone()), t_815.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_817 = (((__nm_btos(t_814.clone())) as u64)).wrapping_add(((__nm_btos(t_815.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_814.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_817)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_818 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_814)) as u64), ((__nm_btos(t_815)) as u64));
t_819 = k_std_str_lower_ascii_e68674d5(t_818);
t_820 = __nm_seq(&*(t_819), &*(Arc::<str>::from("urn:uuid:")));
if (t_820) != 0 {
t_821 = Big::S(9i64);
t_822 = Big::S(36i64);
t_823 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_821.clone(), Big::S(0i64))) | (((__nm_blt(t_822.clone(), Big::S(0i64))) | (((__nm_blt(t_823.clone(), t_821.clone())) | (__nm_blt(__nm_bsub(t_823.clone(), t_821.clone()), t_822.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_824 = (((__nm_btos(t_821.clone())) as u64)).wrapping_add(((__nm_btos(t_822.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_821.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_824)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_825 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_821)) as u64), ((__nm_btos(t_822)) as u64));
t_826 = Big::S(8i64);
t_827 = __nm_bofu(((__nm_sblen(&*(t_825.clone()))) as u128));
if (((__nm_blt(t_826.clone(), Big::S(0i64))) | (__nm_ble(t_827, t_826.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_828 = __nm_sbat(&*(t_825), ((__nm_btos(t_826)) as u64));
t_829 = __nm_bofu(((t_828) as u128));
t_830 = Big::S(45i64);
t_831 = __nm_beq(t_829, t_830);
t_832 = Big::S(9i64);
t_833 = Big::S(36i64);
t_834 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_832.clone(), Big::S(0i64))) | (((__nm_blt(t_833.clone(), Big::S(0i64))) | (((__nm_blt(t_834.clone(), t_832.clone())) | (__nm_blt(__nm_bsub(t_834.clone(), t_832.clone()), t_833.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_835 = (((__nm_btos(t_832.clone())) as u64)).wrapping_add(((__nm_btos(t_833.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_832.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_835)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_836 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_832)) as u64), ((__nm_btos(t_833)) as u64));
t_837 = Big::S(13i64);
t_838 = __nm_bofu(((__nm_sblen(&*(t_836.clone()))) as u128));
if (((__nm_blt(t_837.clone(), Big::S(0i64))) | (__nm_ble(t_838, t_837.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_839 = __nm_sbat(&*(t_836), ((__nm_btos(t_837)) as u64));
t_840 = __nm_bofu(((t_839) as u128));
t_841 = Big::S(45i64);
t_842 = __nm_beq(t_840, t_841);
t_843 = ((t_831) & (t_842));
t_844 = Big::S(9i64);
t_845 = Big::S(36i64);
t_846 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_844.clone(), Big::S(0i64))) | (((__nm_blt(t_845.clone(), Big::S(0i64))) | (((__nm_blt(t_846.clone(), t_844.clone())) | (__nm_blt(__nm_bsub(t_846.clone(), t_844.clone()), t_845.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_847 = (((__nm_btos(t_844.clone())) as u64)).wrapping_add(((__nm_btos(t_845.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_844.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_847)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_848 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_844)) as u64), ((__nm_btos(t_845)) as u64));
t_849 = Big::S(18i64);
t_850 = __nm_bofu(((__nm_sblen(&*(t_848.clone()))) as u128));
if (((__nm_blt(t_849.clone(), Big::S(0i64))) | (__nm_ble(t_850, t_849.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_851 = __nm_sbat(&*(t_848), ((__nm_btos(t_849)) as u64));
t_852 = __nm_bofu(((t_851) as u128));
t_853 = Big::S(45i64);
t_854 = __nm_beq(t_852, t_853);
t_855 = ((t_843) & (t_854));
t_856 = Big::S(9i64);
t_857 = Big::S(36i64);
t_858 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_856.clone(), Big::S(0i64))) | (((__nm_blt(t_857.clone(), Big::S(0i64))) | (((__nm_blt(t_858.clone(), t_856.clone())) | (__nm_blt(__nm_bsub(t_858.clone(), t_856.clone()), t_857.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_859 = (((__nm_btos(t_856.clone())) as u64)).wrapping_add(((__nm_btos(t_857.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_856.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_859)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_860 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_856)) as u64), ((__nm_btos(t_857)) as u64));
t_861 = Big::S(23i64);
t_862 = __nm_bofu(((__nm_sblen(&*(t_860.clone()))) as u128));
if (((__nm_blt(t_861.clone(), Big::S(0i64))) | (__nm_ble(t_862, t_861.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_863 = __nm_sbat(&*(t_860), ((__nm_btos(t_861)) as u64));
t_864 = __nm_bofu(((t_863) as u128));
t_865 = Big::S(45i64);
t_866 = __nm_beq(t_864, t_865);
t_867 = ((t_855) & (t_866));
if (t_867) != 0 {
t_891 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_868(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_892 = Big::S(9i64);
t_893 = Big::S(36i64);
t_894 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_892.clone(), Big::S(0i64))) | (((__nm_blt(t_893.clone(), Big::S(0i64))) | (((__nm_blt(t_894.clone(), t_892.clone())) | (__nm_blt(__nm_bsub(t_894.clone(), t_892.clone()), t_893.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_895 = (((__nm_btos(t_892.clone())) as u64)).wrapping_add(((__nm_btos(t_893.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_892.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_895)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_896 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_892)) as u64), ((__nm_btos(t_893)) as u64));
t_897 = Big::S(0i64);
t_898 = Big::S(8i64);
t_899 = __nm_bofu(((__nm_sblen(&*(t_896.clone()))) as u128));
if (((__nm_blt(t_897.clone(), Big::S(0i64))) | (((__nm_blt(t_898.clone(), Big::S(0i64))) | (((__nm_blt(t_899.clone(), t_897.clone())) | (__nm_blt(__nm_bsub(t_899.clone(), t_897.clone()), t_898.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_900 = (((__nm_btos(t_897.clone())) as u64)).wrapping_add(((__nm_btos(t_898.clone())) as u64));
if ((((((__nm_sbound(&*(t_896.clone()), ((__nm_btos(t_897.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_896.clone()), t_900)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_901 = __nm_sslice(&*(t_896), ((__nm_btos(t_897)) as u64), ((__nm_btos(t_898)) as u64));
t_902 = Big::S(9i64);
t_903 = Big::S(36i64);
t_904 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_902.clone(), Big::S(0i64))) | (((__nm_blt(t_903.clone(), Big::S(0i64))) | (((__nm_blt(t_904.clone(), t_902.clone())) | (__nm_blt(__nm_bsub(t_904.clone(), t_902.clone()), t_903.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_905 = (((__nm_btos(t_902.clone())) as u64)).wrapping_add(((__nm_btos(t_903.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_902.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_905)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_906 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_902)) as u64), ((__nm_btos(t_903)) as u64));
t_907 = Big::S(9i64);
t_908 = Big::S(4i64);
t_909 = __nm_bofu(((__nm_sblen(&*(t_906.clone()))) as u128));
if (((__nm_blt(t_907.clone(), Big::S(0i64))) | (((__nm_blt(t_908.clone(), Big::S(0i64))) | (((__nm_blt(t_909.clone(), t_907.clone())) | (__nm_blt(__nm_bsub(t_909.clone(), t_907.clone()), t_908.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_910 = (((__nm_btos(t_907.clone())) as u64)).wrapping_add(((__nm_btos(t_908.clone())) as u64));
if ((((((__nm_sbound(&*(t_906.clone()), ((__nm_btos(t_907.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_906.clone()), t_910)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_911 = __nm_sslice(&*(t_906), ((__nm_btos(t_907)) as u64), ((__nm_btos(t_908)) as u64));
t_912 = __nm_cat(&*(t_901), &*(t_911));
t_913 = Big::S(9i64);
t_914 = Big::S(36i64);
t_915 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_913.clone(), Big::S(0i64))) | (((__nm_blt(t_914.clone(), Big::S(0i64))) | (((__nm_blt(t_915.clone(), t_913.clone())) | (__nm_blt(__nm_bsub(t_915.clone(), t_913.clone()), t_914.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_916 = (((__nm_btos(t_913.clone())) as u64)).wrapping_add(((__nm_btos(t_914.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_913.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_916)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_917 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_913)) as u64), ((__nm_btos(t_914)) as u64));
t_918 = Big::S(14i64);
t_919 = Big::S(4i64);
t_920 = __nm_bofu(((__nm_sblen(&*(t_917.clone()))) as u128));
if (((__nm_blt(t_918.clone(), Big::S(0i64))) | (((__nm_blt(t_919.clone(), Big::S(0i64))) | (((__nm_blt(t_920.clone(), t_918.clone())) | (__nm_blt(__nm_bsub(t_920.clone(), t_918.clone()), t_919.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_921 = (((__nm_btos(t_918.clone())) as u64)).wrapping_add(((__nm_btos(t_919.clone())) as u64));
if ((((((__nm_sbound(&*(t_917.clone()), ((__nm_btos(t_918.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_917.clone()), t_921)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_922 = __nm_sslice(&*(t_917), ((__nm_btos(t_918)) as u64), ((__nm_btos(t_919)) as u64));
t_923 = __nm_cat(&*(t_912), &*(t_922));
t_924 = Big::S(9i64);
t_925 = Big::S(36i64);
t_926 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_924.clone(), Big::S(0i64))) | (((__nm_blt(t_925.clone(), Big::S(0i64))) | (((__nm_blt(t_926.clone(), t_924.clone())) | (__nm_blt(__nm_bsub(t_926.clone(), t_924.clone()), t_925.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_927 = (((__nm_btos(t_924.clone())) as u64)).wrapping_add(((__nm_btos(t_925.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_924.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_927)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_928 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_924)) as u64), ((__nm_btos(t_925)) as u64));
t_929 = Big::S(19i64);
t_930 = Big::S(4i64);
t_931 = __nm_bofu(((__nm_sblen(&*(t_928.clone()))) as u128));
if (((__nm_blt(t_929.clone(), Big::S(0i64))) | (((__nm_blt(t_930.clone(), Big::S(0i64))) | (((__nm_blt(t_931.clone(), t_929.clone())) | (__nm_blt(__nm_bsub(t_931.clone(), t_929.clone()), t_930.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_932 = (((__nm_btos(t_929.clone())) as u64)).wrapping_add(((__nm_btos(t_930.clone())) as u64));
if ((((((__nm_sbound(&*(t_928.clone()), ((__nm_btos(t_929.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_928.clone()), t_932)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_933 = __nm_sslice(&*(t_928), ((__nm_btos(t_929)) as u64), ((__nm_btos(t_930)) as u64));
t_934 = __nm_cat(&*(t_923), &*(t_933));
t_935 = Big::S(9i64);
t_936 = Big::S(36i64);
t_937 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_935.clone(), Big::S(0i64))) | (((__nm_blt(t_936.clone(), Big::S(0i64))) | (((__nm_blt(t_937.clone(), t_935.clone())) | (__nm_blt(__nm_bsub(t_937.clone(), t_935.clone()), t_936.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_938 = (((__nm_btos(t_935.clone())) as u64)).wrapping_add(((__nm_btos(t_936.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_935.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_938)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_939 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_935)) as u64), ((__nm_btos(t_936)) as u64));
t_940 = Big::S(24i64);
t_941 = Big::S(12i64);
t_942 = __nm_bofu(((__nm_sblen(&*(t_939.clone()))) as u128));
if (((__nm_blt(t_940.clone(), Big::S(0i64))) | (((__nm_blt(t_941.clone(), Big::S(0i64))) | (((__nm_blt(t_942.clone(), t_940.clone())) | (__nm_blt(__nm_bsub(t_942.clone(), t_940.clone()), t_941.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_943 = (((__nm_btos(t_940.clone())) as u64)).wrapping_add(((__nm_btos(t_941.clone())) as u64));
if ((((((__nm_sbound(&*(t_939.clone()), ((__nm_btos(t_940.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_939.clone()), t_943)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_944 = __nm_sslice(&*(t_939), ((__nm_btos(t_940)) as u64), ((__nm_btos(t_941)) as u64));
t_945 = __nm_cat(&*(t_934), &*(t_944));
t_946 = k_std_str_bytes_33c0a508(t_945);
t_947 = k_std_array_all_2c953a97_u(t_891, t_946);
if (t_947) != 0 {
t_948 = Big::S(9i64);
t_949 = Big::S(36i64);
t_950 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_948.clone(), Big::S(0i64))) | (((__nm_blt(t_949.clone(), Big::S(0i64))) | (((__nm_blt(t_950.clone(), t_948.clone())) | (__nm_blt(__nm_bsub(t_950.clone(), t_948.clone()), t_949.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_951 = (((__nm_btos(t_948.clone())) as u64)).wrapping_add(((__nm_btos(t_949.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_948.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_951)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_952 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_948)) as u64), ((__nm_btos(t_949)) as u64));
t_953 = Big::S(0i64);
t_954 = Big::S(8i64);
t_955 = __nm_bofu(((__nm_sblen(&*(t_952.clone()))) as u128));
if (((__nm_blt(t_953.clone(), Big::S(0i64))) | (((__nm_blt(t_954.clone(), Big::S(0i64))) | (((__nm_blt(t_955.clone(), t_953.clone())) | (__nm_blt(__nm_bsub(t_955.clone(), t_953.clone()), t_954.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_956 = (((__nm_btos(t_953.clone())) as u64)).wrapping_add(((__nm_btos(t_954.clone())) as u64));
if ((((((__nm_sbound(&*(t_952.clone()), ((__nm_btos(t_953.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_952.clone()), t_956)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_957 = __nm_sslice(&*(t_952), ((__nm_btos(t_953)) as u64), ((__nm_btos(t_954)) as u64));
t_958 = Big::S(9i64);
t_959 = Big::S(36i64);
t_960 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_958.clone(), Big::S(0i64))) | (((__nm_blt(t_959.clone(), Big::S(0i64))) | (((__nm_blt(t_960.clone(), t_958.clone())) | (__nm_blt(__nm_bsub(t_960.clone(), t_958.clone()), t_959.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_961 = (((__nm_btos(t_958.clone())) as u64)).wrapping_add(((__nm_btos(t_959.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_958.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_961)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_962 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_958)) as u64), ((__nm_btos(t_959)) as u64));
t_963 = Big::S(9i64);
t_964 = Big::S(4i64);
t_965 = __nm_bofu(((__nm_sblen(&*(t_962.clone()))) as u128));
if (((__nm_blt(t_963.clone(), Big::S(0i64))) | (((__nm_blt(t_964.clone(), Big::S(0i64))) | (((__nm_blt(t_965.clone(), t_963.clone())) | (__nm_blt(__nm_bsub(t_965.clone(), t_963.clone()), t_964.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_966 = (((__nm_btos(t_963.clone())) as u64)).wrapping_add(((__nm_btos(t_964.clone())) as u64));
if ((((((__nm_sbound(&*(t_962.clone()), ((__nm_btos(t_963.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_962.clone()), t_966)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_967 = __nm_sslice(&*(t_962), ((__nm_btos(t_963)) as u64), ((__nm_btos(t_964)) as u64));
t_968 = __nm_cat(&*(t_957), &*(t_967));
t_969 = Big::S(9i64);
t_970 = Big::S(36i64);
t_971 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_969.clone(), Big::S(0i64))) | (((__nm_blt(t_970.clone(), Big::S(0i64))) | (((__nm_blt(t_971.clone(), t_969.clone())) | (__nm_blt(__nm_bsub(t_971.clone(), t_969.clone()), t_970.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_972 = (((__nm_btos(t_969.clone())) as u64)).wrapping_add(((__nm_btos(t_970.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_969.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_972)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_973 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_969)) as u64), ((__nm_btos(t_970)) as u64));
t_974 = Big::S(14i64);
t_975 = Big::S(4i64);
t_976 = __nm_bofu(((__nm_sblen(&*(t_973.clone()))) as u128));
if (((__nm_blt(t_974.clone(), Big::S(0i64))) | (((__nm_blt(t_975.clone(), Big::S(0i64))) | (((__nm_blt(t_976.clone(), t_974.clone())) | (__nm_blt(__nm_bsub(t_976.clone(), t_974.clone()), t_975.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_977 = (((__nm_btos(t_974.clone())) as u64)).wrapping_add(((__nm_btos(t_975.clone())) as u64));
if ((((((__nm_sbound(&*(t_973.clone()), ((__nm_btos(t_974.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_973.clone()), t_977)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_978 = __nm_sslice(&*(t_973), ((__nm_btos(t_974)) as u64), ((__nm_btos(t_975)) as u64));
t_979 = __nm_cat(&*(t_968), &*(t_978));
t_980 = Big::S(9i64);
t_981 = Big::S(36i64);
t_982 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_980.clone(), Big::S(0i64))) | (((__nm_blt(t_981.clone(), Big::S(0i64))) | (((__nm_blt(t_982.clone(), t_980.clone())) | (__nm_blt(__nm_bsub(t_982.clone(), t_980.clone()), t_981.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_983 = (((__nm_btos(t_980.clone())) as u64)).wrapping_add(((__nm_btos(t_981.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_980.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_983)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_984 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_980)) as u64), ((__nm_btos(t_981)) as u64));
t_985 = Big::S(19i64);
t_986 = Big::S(4i64);
t_987 = __nm_bofu(((__nm_sblen(&*(t_984.clone()))) as u128));
if (((__nm_blt(t_985.clone(), Big::S(0i64))) | (((__nm_blt(t_986.clone(), Big::S(0i64))) | (((__nm_blt(t_987.clone(), t_985.clone())) | (__nm_blt(__nm_bsub(t_987.clone(), t_985.clone()), t_986.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_988 = (((__nm_btos(t_985.clone())) as u64)).wrapping_add(((__nm_btos(t_986.clone())) as u64));
if ((((((__nm_sbound(&*(t_984.clone()), ((__nm_btos(t_985.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_984.clone()), t_988)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_989 = __nm_sslice(&*(t_984), ((__nm_btos(t_985)) as u64), ((__nm_btos(t_986)) as u64));
t_990 = __nm_cat(&*(t_979), &*(t_989));
t_991 = Big::S(9i64);
t_992 = Big::S(36i64);
t_993 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_991.clone(), Big::S(0i64))) | (((__nm_blt(t_992.clone(), Big::S(0i64))) | (((__nm_blt(t_993.clone(), t_991.clone())) | (__nm_blt(__nm_bsub(t_993.clone(), t_991.clone()), t_992.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_994 = (((__nm_btos(t_991.clone())) as u64)).wrapping_add(((__nm_btos(t_992.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_991.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_994)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_995 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_991)) as u64), ((__nm_btos(t_992)) as u64));
t_996 = Big::S(24i64);
t_997 = Big::S(12i64);
t_998 = __nm_bofu(((__nm_sblen(&*(t_995.clone()))) as u128));
if (((__nm_blt(t_996.clone(), Big::S(0i64))) | (((__nm_blt(t_997.clone(), Big::S(0i64))) | (((__nm_blt(t_998.clone(), t_996.clone())) | (__nm_blt(__nm_bsub(t_998.clone(), t_996.clone()), t_997.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_999 = (((__nm_btos(t_996.clone())) as u64)).wrapping_add(((__nm_btos(t_997.clone())) as u64));
if ((((((__nm_sbound(&*(t_995.clone()), ((__nm_btos(t_996.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_995.clone()), t_999)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1000 = __nm_sslice(&*(t_995), ((__nm_btos(t_996)) as u64), ((__nm_btos(t_997)) as u64));
t_1001 = __nm_cat(&*(t_990), &*(t_1000));
t_1002 = k_std_str_lower_ascii_e68674d5(t_1001);
t_1003 = Big::S(0i64);
t_1004 = Big::S(8i64);
t_1005 = __nm_bofu(((__nm_sblen(&*(t_1002.clone()))) as u128));
if (((__nm_blt(t_1003.clone(), Big::S(0i64))) | (((__nm_blt(t_1004.clone(), Big::S(0i64))) | (((__nm_blt(t_1005.clone(), t_1003.clone())) | (__nm_blt(__nm_bsub(t_1005.clone(), t_1003.clone()), t_1004.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1006 = (((__nm_btos(t_1003.clone())) as u64)).wrapping_add(((__nm_btos(t_1004.clone())) as u64));
if ((((((__nm_sbound(&*(t_1002.clone()), ((__nm_btos(t_1003.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1002.clone()), t_1006)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1007 = __nm_sslice(&*(t_1002), ((__nm_btos(t_1003)) as u64), ((__nm_btos(t_1004)) as u64));
t_1008 = __nm_cat(&*(t_1007), &*(Arc::<str>::from("-")));
t_1009 = Big::S(9i64);
t_1010 = Big::S(36i64);
t_1011 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1009.clone(), Big::S(0i64))) | (((__nm_blt(t_1010.clone(), Big::S(0i64))) | (((__nm_blt(t_1011.clone(), t_1009.clone())) | (__nm_blt(__nm_bsub(t_1011.clone(), t_1009.clone()), t_1010.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1012 = (((__nm_btos(t_1009.clone())) as u64)).wrapping_add(((__nm_btos(t_1010.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1009.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1012)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1013 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1009)) as u64), ((__nm_btos(t_1010)) as u64));
t_1014 = Big::S(0i64);
t_1015 = Big::S(8i64);
t_1016 = __nm_bofu(((__nm_sblen(&*(t_1013.clone()))) as u128));
if (((__nm_blt(t_1014.clone(), Big::S(0i64))) | (((__nm_blt(t_1015.clone(), Big::S(0i64))) | (((__nm_blt(t_1016.clone(), t_1014.clone())) | (__nm_blt(__nm_bsub(t_1016.clone(), t_1014.clone()), t_1015.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1017 = (((__nm_btos(t_1014.clone())) as u64)).wrapping_add(((__nm_btos(t_1015.clone())) as u64));
if ((((((__nm_sbound(&*(t_1013.clone()), ((__nm_btos(t_1014.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1013.clone()), t_1017)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1018 = __nm_sslice(&*(t_1013), ((__nm_btos(t_1014)) as u64), ((__nm_btos(t_1015)) as u64));
t_1019 = Big::S(9i64);
t_1020 = Big::S(36i64);
t_1021 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1019.clone(), Big::S(0i64))) | (((__nm_blt(t_1020.clone(), Big::S(0i64))) | (((__nm_blt(t_1021.clone(), t_1019.clone())) | (__nm_blt(__nm_bsub(t_1021.clone(), t_1019.clone()), t_1020.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1022 = (((__nm_btos(t_1019.clone())) as u64)).wrapping_add(((__nm_btos(t_1020.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1019.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1022)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1023 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1019)) as u64), ((__nm_btos(t_1020)) as u64));
t_1024 = Big::S(9i64);
t_1025 = Big::S(4i64);
t_1026 = __nm_bofu(((__nm_sblen(&*(t_1023.clone()))) as u128));
if (((__nm_blt(t_1024.clone(), Big::S(0i64))) | (((__nm_blt(t_1025.clone(), Big::S(0i64))) | (((__nm_blt(t_1026.clone(), t_1024.clone())) | (__nm_blt(__nm_bsub(t_1026.clone(), t_1024.clone()), t_1025.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1027 = (((__nm_btos(t_1024.clone())) as u64)).wrapping_add(((__nm_btos(t_1025.clone())) as u64));
if ((((((__nm_sbound(&*(t_1023.clone()), ((__nm_btos(t_1024.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1023.clone()), t_1027)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1028 = __nm_sslice(&*(t_1023), ((__nm_btos(t_1024)) as u64), ((__nm_btos(t_1025)) as u64));
t_1029 = __nm_cat(&*(t_1018), &*(t_1028));
t_1030 = Big::S(9i64);
t_1031 = Big::S(36i64);
t_1032 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1030.clone(), Big::S(0i64))) | (((__nm_blt(t_1031.clone(), Big::S(0i64))) | (((__nm_blt(t_1032.clone(), t_1030.clone())) | (__nm_blt(__nm_bsub(t_1032.clone(), t_1030.clone()), t_1031.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1033 = (((__nm_btos(t_1030.clone())) as u64)).wrapping_add(((__nm_btos(t_1031.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1030.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1033)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1034 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1030)) as u64), ((__nm_btos(t_1031)) as u64));
t_1035 = Big::S(14i64);
t_1036 = Big::S(4i64);
t_1037 = __nm_bofu(((__nm_sblen(&*(t_1034.clone()))) as u128));
if (((__nm_blt(t_1035.clone(), Big::S(0i64))) | (((__nm_blt(t_1036.clone(), Big::S(0i64))) | (((__nm_blt(t_1037.clone(), t_1035.clone())) | (__nm_blt(__nm_bsub(t_1037.clone(), t_1035.clone()), t_1036.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1038 = (((__nm_btos(t_1035.clone())) as u64)).wrapping_add(((__nm_btos(t_1036.clone())) as u64));
if ((((((__nm_sbound(&*(t_1034.clone()), ((__nm_btos(t_1035.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1034.clone()), t_1038)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1039 = __nm_sslice(&*(t_1034), ((__nm_btos(t_1035)) as u64), ((__nm_btos(t_1036)) as u64));
t_1040 = __nm_cat(&*(t_1029), &*(t_1039));
t_1041 = Big::S(9i64);
t_1042 = Big::S(36i64);
t_1043 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1041.clone(), Big::S(0i64))) | (((__nm_blt(t_1042.clone(), Big::S(0i64))) | (((__nm_blt(t_1043.clone(), t_1041.clone())) | (__nm_blt(__nm_bsub(t_1043.clone(), t_1041.clone()), t_1042.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1044 = (((__nm_btos(t_1041.clone())) as u64)).wrapping_add(((__nm_btos(t_1042.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1041.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1044)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1045 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1041)) as u64), ((__nm_btos(t_1042)) as u64));
t_1046 = Big::S(19i64);
t_1047 = Big::S(4i64);
t_1048 = __nm_bofu(((__nm_sblen(&*(t_1045.clone()))) as u128));
if (((__nm_blt(t_1046.clone(), Big::S(0i64))) | (((__nm_blt(t_1047.clone(), Big::S(0i64))) | (((__nm_blt(t_1048.clone(), t_1046.clone())) | (__nm_blt(__nm_bsub(t_1048.clone(), t_1046.clone()), t_1047.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1049 = (((__nm_btos(t_1046.clone())) as u64)).wrapping_add(((__nm_btos(t_1047.clone())) as u64));
if ((((((__nm_sbound(&*(t_1045.clone()), ((__nm_btos(t_1046.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1045.clone()), t_1049)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1050 = __nm_sslice(&*(t_1045), ((__nm_btos(t_1046)) as u64), ((__nm_btos(t_1047)) as u64));
t_1051 = __nm_cat(&*(t_1040), &*(t_1050));
t_1052 = Big::S(9i64);
t_1053 = Big::S(36i64);
t_1054 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1052.clone(), Big::S(0i64))) | (((__nm_blt(t_1053.clone(), Big::S(0i64))) | (((__nm_blt(t_1054.clone(), t_1052.clone())) | (__nm_blt(__nm_bsub(t_1054.clone(), t_1052.clone()), t_1053.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1055 = (((__nm_btos(t_1052.clone())) as u64)).wrapping_add(((__nm_btos(t_1053.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1052.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1055)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1056 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1052)) as u64), ((__nm_btos(t_1053)) as u64));
t_1057 = Big::S(24i64);
t_1058 = Big::S(12i64);
t_1059 = __nm_bofu(((__nm_sblen(&*(t_1056.clone()))) as u128));
if (((__nm_blt(t_1057.clone(), Big::S(0i64))) | (((__nm_blt(t_1058.clone(), Big::S(0i64))) | (((__nm_blt(t_1059.clone(), t_1057.clone())) | (__nm_blt(__nm_bsub(t_1059.clone(), t_1057.clone()), t_1058.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1060 = (((__nm_btos(t_1057.clone())) as u64)).wrapping_add(((__nm_btos(t_1058.clone())) as u64));
if ((((((__nm_sbound(&*(t_1056.clone()), ((__nm_btos(t_1057.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1056.clone()), t_1060)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1061 = __nm_sslice(&*(t_1056), ((__nm_btos(t_1057)) as u64), ((__nm_btos(t_1058)) as u64));
t_1062 = __nm_cat(&*(t_1051), &*(t_1061));
t_1063 = k_std_str_lower_ascii_e68674d5(t_1062);
t_1064 = Big::S(8i64);
t_1065 = Big::S(4i64);
t_1066 = __nm_bofu(((__nm_sblen(&*(t_1063.clone()))) as u128));
if (((__nm_blt(t_1064.clone(), Big::S(0i64))) | (((__nm_blt(t_1065.clone(), Big::S(0i64))) | (((__nm_blt(t_1066.clone(), t_1064.clone())) | (__nm_blt(__nm_bsub(t_1066.clone(), t_1064.clone()), t_1065.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1067 = (((__nm_btos(t_1064.clone())) as u64)).wrapping_add(((__nm_btos(t_1065.clone())) as u64));
if ((((((__nm_sbound(&*(t_1063.clone()), ((__nm_btos(t_1064.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1063.clone()), t_1067)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1068 = __nm_sslice(&*(t_1063), ((__nm_btos(t_1064)) as u64), ((__nm_btos(t_1065)) as u64));
t_1069 = __nm_cat(&*(t_1008), &*(t_1068));
t_1070 = __nm_cat(&*(t_1069), &*(Arc::<str>::from("-")));
t_1071 = Big::S(9i64);
t_1072 = Big::S(36i64);
t_1073 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1071.clone(), Big::S(0i64))) | (((__nm_blt(t_1072.clone(), Big::S(0i64))) | (((__nm_blt(t_1073.clone(), t_1071.clone())) | (__nm_blt(__nm_bsub(t_1073.clone(), t_1071.clone()), t_1072.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1074 = (((__nm_btos(t_1071.clone())) as u64)).wrapping_add(((__nm_btos(t_1072.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1071.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1074)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1075 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1071)) as u64), ((__nm_btos(t_1072)) as u64));
t_1076 = Big::S(0i64);
t_1077 = Big::S(8i64);
t_1078 = __nm_bofu(((__nm_sblen(&*(t_1075.clone()))) as u128));
if (((__nm_blt(t_1076.clone(), Big::S(0i64))) | (((__nm_blt(t_1077.clone(), Big::S(0i64))) | (((__nm_blt(t_1078.clone(), t_1076.clone())) | (__nm_blt(__nm_bsub(t_1078.clone(), t_1076.clone()), t_1077.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1079 = (((__nm_btos(t_1076.clone())) as u64)).wrapping_add(((__nm_btos(t_1077.clone())) as u64));
if ((((((__nm_sbound(&*(t_1075.clone()), ((__nm_btos(t_1076.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1075.clone()), t_1079)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1080 = __nm_sslice(&*(t_1075), ((__nm_btos(t_1076)) as u64), ((__nm_btos(t_1077)) as u64));
t_1081 = Big::S(9i64);
t_1082 = Big::S(36i64);
t_1083 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1081.clone(), Big::S(0i64))) | (((__nm_blt(t_1082.clone(), Big::S(0i64))) | (((__nm_blt(t_1083.clone(), t_1081.clone())) | (__nm_blt(__nm_bsub(t_1083.clone(), t_1081.clone()), t_1082.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1084 = (((__nm_btos(t_1081.clone())) as u64)).wrapping_add(((__nm_btos(t_1082.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1081.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1084)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1085 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1081)) as u64), ((__nm_btos(t_1082)) as u64));
t_1086 = Big::S(9i64);
t_1087 = Big::S(4i64);
t_1088 = __nm_bofu(((__nm_sblen(&*(t_1085.clone()))) as u128));
if (((__nm_blt(t_1086.clone(), Big::S(0i64))) | (((__nm_blt(t_1087.clone(), Big::S(0i64))) | (((__nm_blt(t_1088.clone(), t_1086.clone())) | (__nm_blt(__nm_bsub(t_1088.clone(), t_1086.clone()), t_1087.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1089 = (((__nm_btos(t_1086.clone())) as u64)).wrapping_add(((__nm_btos(t_1087.clone())) as u64));
if ((((((__nm_sbound(&*(t_1085.clone()), ((__nm_btos(t_1086.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1085.clone()), t_1089)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1090 = __nm_sslice(&*(t_1085), ((__nm_btos(t_1086)) as u64), ((__nm_btos(t_1087)) as u64));
t_1091 = __nm_cat(&*(t_1080), &*(t_1090));
t_1092 = Big::S(9i64);
t_1093 = Big::S(36i64);
t_1094 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1092.clone(), Big::S(0i64))) | (((__nm_blt(t_1093.clone(), Big::S(0i64))) | (((__nm_blt(t_1094.clone(), t_1092.clone())) | (__nm_blt(__nm_bsub(t_1094.clone(), t_1092.clone()), t_1093.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1095 = (((__nm_btos(t_1092.clone())) as u64)).wrapping_add(((__nm_btos(t_1093.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1092.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1095)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1096 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1092)) as u64), ((__nm_btos(t_1093)) as u64));
t_1097 = Big::S(14i64);
t_1098 = Big::S(4i64);
t_1099 = __nm_bofu(((__nm_sblen(&*(t_1096.clone()))) as u128));
if (((__nm_blt(t_1097.clone(), Big::S(0i64))) | (((__nm_blt(t_1098.clone(), Big::S(0i64))) | (((__nm_blt(t_1099.clone(), t_1097.clone())) | (__nm_blt(__nm_bsub(t_1099.clone(), t_1097.clone()), t_1098.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1100 = (((__nm_btos(t_1097.clone())) as u64)).wrapping_add(((__nm_btos(t_1098.clone())) as u64));
if ((((((__nm_sbound(&*(t_1096.clone()), ((__nm_btos(t_1097.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1096.clone()), t_1100)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1101 = __nm_sslice(&*(t_1096), ((__nm_btos(t_1097)) as u64), ((__nm_btos(t_1098)) as u64));
t_1102 = __nm_cat(&*(t_1091), &*(t_1101));
t_1103 = Big::S(9i64);
t_1104 = Big::S(36i64);
t_1105 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1103.clone(), Big::S(0i64))) | (((__nm_blt(t_1104.clone(), Big::S(0i64))) | (((__nm_blt(t_1105.clone(), t_1103.clone())) | (__nm_blt(__nm_bsub(t_1105.clone(), t_1103.clone()), t_1104.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1106 = (((__nm_btos(t_1103.clone())) as u64)).wrapping_add(((__nm_btos(t_1104.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1103.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1106)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1107 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1103)) as u64), ((__nm_btos(t_1104)) as u64));
t_1108 = Big::S(19i64);
t_1109 = Big::S(4i64);
t_1110 = __nm_bofu(((__nm_sblen(&*(t_1107.clone()))) as u128));
if (((__nm_blt(t_1108.clone(), Big::S(0i64))) | (((__nm_blt(t_1109.clone(), Big::S(0i64))) | (((__nm_blt(t_1110.clone(), t_1108.clone())) | (__nm_blt(__nm_bsub(t_1110.clone(), t_1108.clone()), t_1109.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1111 = (((__nm_btos(t_1108.clone())) as u64)).wrapping_add(((__nm_btos(t_1109.clone())) as u64));
if ((((((__nm_sbound(&*(t_1107.clone()), ((__nm_btos(t_1108.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1107.clone()), t_1111)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1112 = __nm_sslice(&*(t_1107), ((__nm_btos(t_1108)) as u64), ((__nm_btos(t_1109)) as u64));
t_1113 = __nm_cat(&*(t_1102), &*(t_1112));
t_1114 = Big::S(9i64);
t_1115 = Big::S(36i64);
t_1116 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1114.clone(), Big::S(0i64))) | (((__nm_blt(t_1115.clone(), Big::S(0i64))) | (((__nm_blt(t_1116.clone(), t_1114.clone())) | (__nm_blt(__nm_bsub(t_1116.clone(), t_1114.clone()), t_1115.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1117 = (((__nm_btos(t_1114.clone())) as u64)).wrapping_add(((__nm_btos(t_1115.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1114.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1117)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1118 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1114)) as u64), ((__nm_btos(t_1115)) as u64));
t_1119 = Big::S(24i64);
t_1120 = Big::S(12i64);
t_1121 = __nm_bofu(((__nm_sblen(&*(t_1118.clone()))) as u128));
if (((__nm_blt(t_1119.clone(), Big::S(0i64))) | (((__nm_blt(t_1120.clone(), Big::S(0i64))) | (((__nm_blt(t_1121.clone(), t_1119.clone())) | (__nm_blt(__nm_bsub(t_1121.clone(), t_1119.clone()), t_1120.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1122 = (((__nm_btos(t_1119.clone())) as u64)).wrapping_add(((__nm_btos(t_1120.clone())) as u64));
if ((((((__nm_sbound(&*(t_1118.clone()), ((__nm_btos(t_1119.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1118.clone()), t_1122)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1123 = __nm_sslice(&*(t_1118), ((__nm_btos(t_1119)) as u64), ((__nm_btos(t_1120)) as u64));
t_1124 = __nm_cat(&*(t_1113), &*(t_1123));
t_1125 = k_std_str_lower_ascii_e68674d5(t_1124);
t_1126 = Big::S(12i64);
t_1127 = Big::S(4i64);
t_1128 = __nm_bofu(((__nm_sblen(&*(t_1125.clone()))) as u128));
if (((__nm_blt(t_1126.clone(), Big::S(0i64))) | (((__nm_blt(t_1127.clone(), Big::S(0i64))) | (((__nm_blt(t_1128.clone(), t_1126.clone())) | (__nm_blt(__nm_bsub(t_1128.clone(), t_1126.clone()), t_1127.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1129 = (((__nm_btos(t_1126.clone())) as u64)).wrapping_add(((__nm_btos(t_1127.clone())) as u64));
if ((((((__nm_sbound(&*(t_1125.clone()), ((__nm_btos(t_1126.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1125.clone()), t_1129)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1130 = __nm_sslice(&*(t_1125), ((__nm_btos(t_1126)) as u64), ((__nm_btos(t_1127)) as u64));
t_1131 = __nm_cat(&*(t_1070), &*(t_1130));
t_1132 = __nm_cat(&*(t_1131), &*(Arc::<str>::from("-")));
t_1133 = Big::S(9i64);
t_1134 = Big::S(36i64);
t_1135 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1133.clone(), Big::S(0i64))) | (((__nm_blt(t_1134.clone(), Big::S(0i64))) | (((__nm_blt(t_1135.clone(), t_1133.clone())) | (__nm_blt(__nm_bsub(t_1135.clone(), t_1133.clone()), t_1134.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1136 = (((__nm_btos(t_1133.clone())) as u64)).wrapping_add(((__nm_btos(t_1134.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1133.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1136)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1137 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1133)) as u64), ((__nm_btos(t_1134)) as u64));
t_1138 = Big::S(0i64);
t_1139 = Big::S(8i64);
t_1140 = __nm_bofu(((__nm_sblen(&*(t_1137.clone()))) as u128));
if (((__nm_blt(t_1138.clone(), Big::S(0i64))) | (((__nm_blt(t_1139.clone(), Big::S(0i64))) | (((__nm_blt(t_1140.clone(), t_1138.clone())) | (__nm_blt(__nm_bsub(t_1140.clone(), t_1138.clone()), t_1139.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1141 = (((__nm_btos(t_1138.clone())) as u64)).wrapping_add(((__nm_btos(t_1139.clone())) as u64));
if ((((((__nm_sbound(&*(t_1137.clone()), ((__nm_btos(t_1138.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1137.clone()), t_1141)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1142 = __nm_sslice(&*(t_1137), ((__nm_btos(t_1138)) as u64), ((__nm_btos(t_1139)) as u64));
t_1143 = Big::S(9i64);
t_1144 = Big::S(36i64);
t_1145 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1143.clone(), Big::S(0i64))) | (((__nm_blt(t_1144.clone(), Big::S(0i64))) | (((__nm_blt(t_1145.clone(), t_1143.clone())) | (__nm_blt(__nm_bsub(t_1145.clone(), t_1143.clone()), t_1144.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1146 = (((__nm_btos(t_1143.clone())) as u64)).wrapping_add(((__nm_btos(t_1144.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1143.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1146)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1147 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1143)) as u64), ((__nm_btos(t_1144)) as u64));
t_1148 = Big::S(9i64);
t_1149 = Big::S(4i64);
t_1150 = __nm_bofu(((__nm_sblen(&*(t_1147.clone()))) as u128));
if (((__nm_blt(t_1148.clone(), Big::S(0i64))) | (((__nm_blt(t_1149.clone(), Big::S(0i64))) | (((__nm_blt(t_1150.clone(), t_1148.clone())) | (__nm_blt(__nm_bsub(t_1150.clone(), t_1148.clone()), t_1149.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1151 = (((__nm_btos(t_1148.clone())) as u64)).wrapping_add(((__nm_btos(t_1149.clone())) as u64));
if ((((((__nm_sbound(&*(t_1147.clone()), ((__nm_btos(t_1148.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1147.clone()), t_1151)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1152 = __nm_sslice(&*(t_1147), ((__nm_btos(t_1148)) as u64), ((__nm_btos(t_1149)) as u64));
t_1153 = __nm_cat(&*(t_1142), &*(t_1152));
t_1154 = Big::S(9i64);
t_1155 = Big::S(36i64);
t_1156 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1154.clone(), Big::S(0i64))) | (((__nm_blt(t_1155.clone(), Big::S(0i64))) | (((__nm_blt(t_1156.clone(), t_1154.clone())) | (__nm_blt(__nm_bsub(t_1156.clone(), t_1154.clone()), t_1155.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1157 = (((__nm_btos(t_1154.clone())) as u64)).wrapping_add(((__nm_btos(t_1155.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1154.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1157)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1158 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1154)) as u64), ((__nm_btos(t_1155)) as u64));
t_1159 = Big::S(14i64);
t_1160 = Big::S(4i64);
t_1161 = __nm_bofu(((__nm_sblen(&*(t_1158.clone()))) as u128));
if (((__nm_blt(t_1159.clone(), Big::S(0i64))) | (((__nm_blt(t_1160.clone(), Big::S(0i64))) | (((__nm_blt(t_1161.clone(), t_1159.clone())) | (__nm_blt(__nm_bsub(t_1161.clone(), t_1159.clone()), t_1160.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1162 = (((__nm_btos(t_1159.clone())) as u64)).wrapping_add(((__nm_btos(t_1160.clone())) as u64));
if ((((((__nm_sbound(&*(t_1158.clone()), ((__nm_btos(t_1159.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1158.clone()), t_1162)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1163 = __nm_sslice(&*(t_1158), ((__nm_btos(t_1159)) as u64), ((__nm_btos(t_1160)) as u64));
t_1164 = __nm_cat(&*(t_1153), &*(t_1163));
t_1165 = Big::S(9i64);
t_1166 = Big::S(36i64);
t_1167 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1165.clone(), Big::S(0i64))) | (((__nm_blt(t_1166.clone(), Big::S(0i64))) | (((__nm_blt(t_1167.clone(), t_1165.clone())) | (__nm_blt(__nm_bsub(t_1167.clone(), t_1165.clone()), t_1166.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1168 = (((__nm_btos(t_1165.clone())) as u64)).wrapping_add(((__nm_btos(t_1166.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1165.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1168)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1169 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1165)) as u64), ((__nm_btos(t_1166)) as u64));
t_1170 = Big::S(19i64);
t_1171 = Big::S(4i64);
t_1172 = __nm_bofu(((__nm_sblen(&*(t_1169.clone()))) as u128));
if (((__nm_blt(t_1170.clone(), Big::S(0i64))) | (((__nm_blt(t_1171.clone(), Big::S(0i64))) | (((__nm_blt(t_1172.clone(), t_1170.clone())) | (__nm_blt(__nm_bsub(t_1172.clone(), t_1170.clone()), t_1171.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1173 = (((__nm_btos(t_1170.clone())) as u64)).wrapping_add(((__nm_btos(t_1171.clone())) as u64));
if ((((((__nm_sbound(&*(t_1169.clone()), ((__nm_btos(t_1170.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1169.clone()), t_1173)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1174 = __nm_sslice(&*(t_1169), ((__nm_btos(t_1170)) as u64), ((__nm_btos(t_1171)) as u64));
t_1175 = __nm_cat(&*(t_1164), &*(t_1174));
t_1176 = Big::S(9i64);
t_1177 = Big::S(36i64);
t_1178 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1176.clone(), Big::S(0i64))) | (((__nm_blt(t_1177.clone(), Big::S(0i64))) | (((__nm_blt(t_1178.clone(), t_1176.clone())) | (__nm_blt(__nm_bsub(t_1178.clone(), t_1176.clone()), t_1177.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1179 = (((__nm_btos(t_1176.clone())) as u64)).wrapping_add(((__nm_btos(t_1177.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1176.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1179)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1180 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1176)) as u64), ((__nm_btos(t_1177)) as u64));
t_1181 = Big::S(24i64);
t_1182 = Big::S(12i64);
t_1183 = __nm_bofu(((__nm_sblen(&*(t_1180.clone()))) as u128));
if (((__nm_blt(t_1181.clone(), Big::S(0i64))) | (((__nm_blt(t_1182.clone(), Big::S(0i64))) | (((__nm_blt(t_1183.clone(), t_1181.clone())) | (__nm_blt(__nm_bsub(t_1183.clone(), t_1181.clone()), t_1182.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1184 = (((__nm_btos(t_1181.clone())) as u64)).wrapping_add(((__nm_btos(t_1182.clone())) as u64));
if ((((((__nm_sbound(&*(t_1180.clone()), ((__nm_btos(t_1181.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1180.clone()), t_1184)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1185 = __nm_sslice(&*(t_1180), ((__nm_btos(t_1181)) as u64), ((__nm_btos(t_1182)) as u64));
t_1186 = __nm_cat(&*(t_1175), &*(t_1185));
t_1187 = k_std_str_lower_ascii_e68674d5(t_1186);
t_1188 = Big::S(16i64);
t_1189 = Big::S(4i64);
t_1190 = __nm_bofu(((__nm_sblen(&*(t_1187.clone()))) as u128));
if (((__nm_blt(t_1188.clone(), Big::S(0i64))) | (((__nm_blt(t_1189.clone(), Big::S(0i64))) | (((__nm_blt(t_1190.clone(), t_1188.clone())) | (__nm_blt(__nm_bsub(t_1190.clone(), t_1188.clone()), t_1189.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1191 = (((__nm_btos(t_1188.clone())) as u64)).wrapping_add(((__nm_btos(t_1189.clone())) as u64));
if ((((((__nm_sbound(&*(t_1187.clone()), ((__nm_btos(t_1188.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1187.clone()), t_1191)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1192 = __nm_sslice(&*(t_1187), ((__nm_btos(t_1188)) as u64), ((__nm_btos(t_1189)) as u64));
t_1193 = __nm_cat(&*(t_1132), &*(t_1192));
t_1194 = __nm_cat(&*(t_1193), &*(Arc::<str>::from("-")));
t_1195 = Big::S(9i64);
t_1196 = Big::S(36i64);
t_1197 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1195.clone(), Big::S(0i64))) | (((__nm_blt(t_1196.clone(), Big::S(0i64))) | (((__nm_blt(t_1197.clone(), t_1195.clone())) | (__nm_blt(__nm_bsub(t_1197.clone(), t_1195.clone()), t_1196.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1198 = (((__nm_btos(t_1195.clone())) as u64)).wrapping_add(((__nm_btos(t_1196.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1195.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1198)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1199 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1195)) as u64), ((__nm_btos(t_1196)) as u64));
t_1200 = Big::S(0i64);
t_1201 = Big::S(8i64);
t_1202 = __nm_bofu(((__nm_sblen(&*(t_1199.clone()))) as u128));
if (((__nm_blt(t_1200.clone(), Big::S(0i64))) | (((__nm_blt(t_1201.clone(), Big::S(0i64))) | (((__nm_blt(t_1202.clone(), t_1200.clone())) | (__nm_blt(__nm_bsub(t_1202.clone(), t_1200.clone()), t_1201.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1203 = (((__nm_btos(t_1200.clone())) as u64)).wrapping_add(((__nm_btos(t_1201.clone())) as u64));
if ((((((__nm_sbound(&*(t_1199.clone()), ((__nm_btos(t_1200.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1199.clone()), t_1203)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1204 = __nm_sslice(&*(t_1199), ((__nm_btos(t_1200)) as u64), ((__nm_btos(t_1201)) as u64));
t_1205 = Big::S(9i64);
t_1206 = Big::S(36i64);
t_1207 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1205.clone(), Big::S(0i64))) | (((__nm_blt(t_1206.clone(), Big::S(0i64))) | (((__nm_blt(t_1207.clone(), t_1205.clone())) | (__nm_blt(__nm_bsub(t_1207.clone(), t_1205.clone()), t_1206.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1208 = (((__nm_btos(t_1205.clone())) as u64)).wrapping_add(((__nm_btos(t_1206.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1205.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1208)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1209 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1205)) as u64), ((__nm_btos(t_1206)) as u64));
t_1210 = Big::S(9i64);
t_1211 = Big::S(4i64);
t_1212 = __nm_bofu(((__nm_sblen(&*(t_1209.clone()))) as u128));
if (((__nm_blt(t_1210.clone(), Big::S(0i64))) | (((__nm_blt(t_1211.clone(), Big::S(0i64))) | (((__nm_blt(t_1212.clone(), t_1210.clone())) | (__nm_blt(__nm_bsub(t_1212.clone(), t_1210.clone()), t_1211.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1213 = (((__nm_btos(t_1210.clone())) as u64)).wrapping_add(((__nm_btos(t_1211.clone())) as u64));
if ((((((__nm_sbound(&*(t_1209.clone()), ((__nm_btos(t_1210.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1209.clone()), t_1213)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1214 = __nm_sslice(&*(t_1209), ((__nm_btos(t_1210)) as u64), ((__nm_btos(t_1211)) as u64));
t_1215 = __nm_cat(&*(t_1204), &*(t_1214));
t_1216 = Big::S(9i64);
t_1217 = Big::S(36i64);
t_1218 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1216.clone(), Big::S(0i64))) | (((__nm_blt(t_1217.clone(), Big::S(0i64))) | (((__nm_blt(t_1218.clone(), t_1216.clone())) | (__nm_blt(__nm_bsub(t_1218.clone(), t_1216.clone()), t_1217.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1219 = (((__nm_btos(t_1216.clone())) as u64)).wrapping_add(((__nm_btos(t_1217.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1216.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1219)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1220 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1216)) as u64), ((__nm_btos(t_1217)) as u64));
t_1221 = Big::S(14i64);
t_1222 = Big::S(4i64);
t_1223 = __nm_bofu(((__nm_sblen(&*(t_1220.clone()))) as u128));
if (((__nm_blt(t_1221.clone(), Big::S(0i64))) | (((__nm_blt(t_1222.clone(), Big::S(0i64))) | (((__nm_blt(t_1223.clone(), t_1221.clone())) | (__nm_blt(__nm_bsub(t_1223.clone(), t_1221.clone()), t_1222.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1224 = (((__nm_btos(t_1221.clone())) as u64)).wrapping_add(((__nm_btos(t_1222.clone())) as u64));
if ((((((__nm_sbound(&*(t_1220.clone()), ((__nm_btos(t_1221.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1220.clone()), t_1224)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1225 = __nm_sslice(&*(t_1220), ((__nm_btos(t_1221)) as u64), ((__nm_btos(t_1222)) as u64));
t_1226 = __nm_cat(&*(t_1215), &*(t_1225));
t_1227 = Big::S(9i64);
t_1228 = Big::S(36i64);
t_1229 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1227.clone(), Big::S(0i64))) | (((__nm_blt(t_1228.clone(), Big::S(0i64))) | (((__nm_blt(t_1229.clone(), t_1227.clone())) | (__nm_blt(__nm_bsub(t_1229.clone(), t_1227.clone()), t_1228.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1230 = (((__nm_btos(t_1227.clone())) as u64)).wrapping_add(((__nm_btos(t_1228.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1227.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1230)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1231 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1227)) as u64), ((__nm_btos(t_1228)) as u64));
t_1232 = Big::S(19i64);
t_1233 = Big::S(4i64);
t_1234 = __nm_bofu(((__nm_sblen(&*(t_1231.clone()))) as u128));
if (((__nm_blt(t_1232.clone(), Big::S(0i64))) | (((__nm_blt(t_1233.clone(), Big::S(0i64))) | (((__nm_blt(t_1234.clone(), t_1232.clone())) | (__nm_blt(__nm_bsub(t_1234.clone(), t_1232.clone()), t_1233.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1235 = (((__nm_btos(t_1232.clone())) as u64)).wrapping_add(((__nm_btos(t_1233.clone())) as u64));
if ((((((__nm_sbound(&*(t_1231.clone()), ((__nm_btos(t_1232.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1231.clone()), t_1235)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1236 = __nm_sslice(&*(t_1231), ((__nm_btos(t_1232)) as u64), ((__nm_btos(t_1233)) as u64));
t_1237 = __nm_cat(&*(t_1226), &*(t_1236));
t_1238 = Big::S(9i64);
t_1239 = Big::S(36i64);
t_1240 = __nm_bofu(((__nm_sblen(&*(t_13.clone()))) as u128));
if (((__nm_blt(t_1238.clone(), Big::S(0i64))) | (((__nm_blt(t_1239.clone(), Big::S(0i64))) | (((__nm_blt(t_1240.clone(), t_1238.clone())) | (__nm_blt(__nm_bsub(t_1240.clone(), t_1238.clone()), t_1239.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1241 = (((__nm_btos(t_1238.clone())) as u64)).wrapping_add(((__nm_btos(t_1239.clone())) as u64));
if ((((((__nm_sbound(&*(t_13.clone()), ((__nm_btos(t_1238.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_13.clone()), t_1241)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1242 = __nm_sslice(&*(t_13.clone()), ((__nm_btos(t_1238)) as u64), ((__nm_btos(t_1239)) as u64));
t_1243 = Big::S(24i64);
t_1244 = Big::S(12i64);
t_1245 = __nm_bofu(((__nm_sblen(&*(t_1242.clone()))) as u128));
if (((__nm_blt(t_1243.clone(), Big::S(0i64))) | (((__nm_blt(t_1244.clone(), Big::S(0i64))) | (((__nm_blt(t_1245.clone(), t_1243.clone())) | (__nm_blt(__nm_bsub(t_1245.clone(), t_1243.clone()), t_1244.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1246 = (((__nm_btos(t_1243.clone())) as u64)).wrapping_add(((__nm_btos(t_1244.clone())) as u64));
if ((((((__nm_sbound(&*(t_1242.clone()), ((__nm_btos(t_1243.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1242.clone()), t_1246)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1247 = __nm_sslice(&*(t_1242), ((__nm_btos(t_1243)) as u64), ((__nm_btos(t_1244)) as u64));
t_1248 = __nm_cat(&*(t_1237), &*(t_1247));
t_1249 = k_std_str_lower_ascii_e68674d5(t_1248);
t_1250 = Big::S(20i64);
t_1251 = Big::S(12i64);
t_1252 = __nm_bofu(((__nm_sblen(&*(t_1249.clone()))) as u128));
if (((__nm_blt(t_1250.clone(), Big::S(0i64))) | (((__nm_blt(t_1251.clone(), Big::S(0i64))) | (((__nm_blt(t_1252.clone(), t_1250.clone())) | (__nm_blt(__nm_bsub(t_1252.clone(), t_1250.clone()), t_1251.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1253 = (((__nm_btos(t_1250.clone())) as u64)).wrapping_add(((__nm_btos(t_1251.clone())) as u64));
if ((((((__nm_sbound(&*(t_1249.clone()), ((__nm_btos(t_1250.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1249.clone()), t_1253)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1254 = __nm_sslice(&*(t_1249), ((__nm_btos(t_1250)) as u64), ((__nm_btos(t_1251)) as u64));
t_1255 = __nm_cat(&*(t_1194), &*(t_1254));
r_1256 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1255)) };
} else {
r_1256 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1257 = r_1256;
} else {
r_1257 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1258 = r_1257;
} else {
r_1258 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1259 = r_1258;
} else {
r_1259 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1260 = r_1259;
}
r_1261 = r_1260;
}
r_1262 = r_1261;
}
r_1263 = r_1262;
} else {
r_1263 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
{ let __nm_s = r_1263;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_1264 = k_strata_kernel_debug_str_366768f8(t_13);
t_1265 = __nm_cat(&*(t_1264), &*(Arc::<str>::from(" is not a segment id")));
r_1269 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C1(t_1265)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1266 = __f0.clone();
t_1267 = Tstrata_types_Uuid { f_0: v_1266 };
t_1268 = Tstrata_types_SegmentId { f_0: t_1267 };
r_1269 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C0(t_1268)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1269;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d3421c51::C0(__f0) => {
v_1270 = __f0.clone();
t_1271 = { let mut __t = v_17; let __v = v_1270; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1273 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_1271)) };
}
__nm_Tstrata_types_Result_d3421c51::C1(__f0) => {
v_1272 = __f0.clone();
r_1273 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1272)) };
}
_ => {
__nm_trap();
}
}
}
r_1275 = r_1273;
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
v_1274 = __f0.clone();
r_1275 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1274)) };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_1275;
t_14 = (t_14).wrapping_add(1u64);
}
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
v_1276 = __f0.clone();
t_1277 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_1278 = k_std_set_of_array_5d69e94c_u(t_1277, v_1276);
t_1279 = k_std_set_elements_401a9c15(t_1278);
t_1280 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C1(t_1279)) };
r_1282 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_1280)) };
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
v_1281 = __f0.clone();
r_1282 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(v_1281)) };
}
_ => {
__nm_trap();
}
}
}
r_1283 = r_1282;
}
r_1284 = r_1283;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1284;
match &*__nm_s.v {
__nm_Tstrata_types_Result_31c6ac90::C0(__f0) => {
v_1285 = __f0.clone();
{ let __nm_s = cp_1286;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_1287 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C0) };
r_1319 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_1287)) };
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1288 = __f0.clone();
t_1289 = __nm_bofu((((v_1288.len() as u64)) as u128));
t_1290 = Big::S(0i64);
t_1291 = __nm_beq(t_1289, t_1290);
if (t_1291) != 0 {
r_1318 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(Arc::<str>::from("units names no unit, so it would match nothing"))) };
} else {
t_1292 = Arc::new(Vec::<Tstrata_types_LedgerUnit>::new());
t_1293 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_1292)) };
t_1294 = t_1293;
t_1296 = 0u64;
t_1297 = (v_1288.len() as u64);
'l_L_1298: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1296) >= (t_1297)) as u8)) != 0 {
break 'l_L_1298;
} else {
}
t_1295 = v_1288[__nm_ix(t_1296)].clone();
{ let __nm_s = t_1294;
match &*__nm_s.v {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
v_1299 = __f0.clone();
t_1300 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(t_1295);
{ let __nm_s = t_1300;
match &*__nm_s.v {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
v_1301 = __f0.clone();
r_1304 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C0(v_1301)) };
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
v_1302 = __f0.clone();
t_1303 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1302);
r_1304 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(t_1303)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1304;
match &*__nm_s.v {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
v_1305 = __f0.clone();
t_1306 = { let mut __t = v_1299; let __v = v_1305; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1308 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_1306)) };
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
v_1307 = __f0.clone();
r_1308 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1307)) };
}
_ => {
__nm_trap();
}
}
}
r_1310 = r_1308;
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
v_1309 = __f0.clone();
r_1310 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1309)) };
}
_ => {
__nm_trap();
}
}
}
t_1294 = r_1310;
t_1296 = (t_1296).wrapping_add(1u64);
}
{ let __nm_s = t_1294;
match &*__nm_s.v {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
v_1311 = __f0.clone();
t_1312 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_1313 = k_std_set_of_array_e20b57f9_u(t_1312, v_1311);
t_1314 = k_std_set_elements_107799d0(t_1313);
t_1315 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C1(t_1314)) };
r_1317 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_1315)) };
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
v_1316 = __f0.clone();
r_1317 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(v_1316)) };
}
_ => {
__nm_trap();
}
}
}
r_1318 = r_1317;
}
r_1319 = r_1318;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1319;
match &*__nm_s.v {
__nm_Tstrata_types_Result_35f0b83f::C0(__f0) => {
v_1320 = __f0.clone();
{ let __nm_s = cp_1321;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_1322 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C0) };
r_1350 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_1322)) };
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1323 = __f0.clone();
t_1324 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_1325 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_1324)) };
t_1326 = t_1325;
t_1328 = 0u64;
t_1329 = (v_1323.len() as u64);
'l_L_1330: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1328) >= (t_1329)) as u8)) != 0 {
break 'l_L_1330;
} else {
}
t_1327 = v_1323[__nm_ix(t_1328)].clone();
{ let __nm_s = t_1326;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
v_1331 = __f0.clone();
t_1332 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_1327);
{ let __nm_s = t_1332;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_1333 = __f0.clone();
r_1336 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C0(v_1333)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_1334 = __f0.clone();
t_1335 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1334);
r_1336 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(t_1335)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1336;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
v_1337 = __f0.clone();
t_1338 = { let mut __t = v_1331; let __v = v_1337; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1340 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_1338)) };
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
v_1339 = __f0.clone();
r_1340 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1339)) };
}
_ => {
__nm_trap();
}
}
}
r_1342 = r_1340;
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
v_1341 = __f0.clone();
r_1342 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1341)) };
}
_ => {
__nm_trap();
}
}
}
t_1326 = r_1342;
t_1328 = (t_1328).wrapping_add(1u64);
}
{ let __nm_s = t_1326;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
v_1343 = __f0.clone();
t_1344 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1345 = k_std_set_of_array_d9fc5f50_u(t_1344, v_1343);
t_1346 = k_std_set_elements_f0e6db89(t_1345);
t_1347 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C1(t_1346)) };
r_1349 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_1347)) };
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
v_1348 = __f0.clone();
r_1349 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C1(v_1348)) };
}
_ => {
__nm_trap();
}
}
}
r_1350 = r_1349;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1350;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b7cb754b::C0(__f0) => {
v_1351 = __f0.clone();
{ let __nm_s = cp_1352;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_1353 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C0) };
r_1412 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_1353)) };
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1354 = __f0.clone();
t_1355 = Arc::new(Vec::<Tstrata_types_EventKind>::new());
t_1356 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_1355)) };
t_1357 = t_1356;
t_1359 = 0u64;
t_1360 = (v_1354.len() as u64);
'l_L_1361: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1359) >= (t_1360)) as u8)) != 0 {
break 'l_L_1361;
} else {
}
t_1358 = v_1354[__nm_ix(t_1359)].clone();
{ let __nm_s = t_1357;
match &*__nm_s.v {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
v_1362 = __f0.clone();
t_1363 = k_strata_kernel_model_EventKind_new_6678b2bb(t_1358.clone());
{ let __nm_s = t_1363;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e73f096c::C0(__f0) => {
v_1364 = __f0.clone();
t_1365 = k_std_str_starts_with_27c40306_u(t_1358.clone(), Arc::<str>::from("app."));
if (t_1365) != 0 {
t_1366 = k_strata_kernel_debug_str_366768f8(t_1358);
t_1367 = __nm_cat(&*(Arc::<str>::from("the event kind ")), &*(t_1366));
t_1368 = __nm_cat(&*(t_1367), &*(Arc::<str>::from(" is declared by the tenant, and the kernel has no declare-event-kind or emit-event, so no tenant kind is emitted")));
r_1392 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1368)) };
} else {
t_1371 = { let __c0 = t_1358.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_1369(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_1372 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1373 = k_std_array_any_2cbde623_u(t_1371, t_1372);
if (t_1373) != 0 {
r_1391 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C0(v_1364)) };
} else {
t_1374 = k_strata_kernel_debug_str_366768f8(t_1358);
t_1375 = __nm_cat(&*(Arc::<str>::from("the event kind ")), &*(t_1374));
t_1376 = __nm_cat(&*(t_1375), &*(Arc::<str>::from(" is not emitted; the kinds are ")));
t_1377 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1378 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1379 = t_1378;
t_1381 = 0u64;
t_1382 = (t_1377.len() as u64);
'l_L_1383: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1381) >= (t_1382)) as u8)) != 0 {
break 'l_L_1383;
} else {
}
t_1380 = t_1377[__nm_ix(t_1381)].clone();
{ let __nm_s = t_1379;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1387 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1380)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1384 = __f0.clone();
t_1385 = __nm_cat(&*(v_1384), &*(Arc::<str>::from(", ")));
t_1386 = __nm_cat(&*(t_1385), &*(t_1380));
r_1387 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1386)) };
}
_ => {
__nm_trap();
}
}
}
t_1379 = r_1387;
t_1381 = (t_1381).wrapping_add(1u64);
}
{ let __nm_s = t_1379;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1389 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1388 = __f0.clone();
r_1389 = v_1388;
}
_ => {
__nm_trap();
}
}
}
t_1390 = __nm_cat(&*(t_1376), &*(r_1389));
r_1391 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1390)) };
}
r_1392 = r_1391;
}
r_1398 = r_1392;
}
__nm_Tstrata_types_Result_e73f096c::C1(__f0) => {
v_1393 = __f0.clone();
t_1394 = k_strata_kernel_debug_str_366768f8(t_1358);
t_1395 = __nm_cat(&*(t_1394), &*(Arc::<str>::from(" is not an event kind: ")));
t_1396 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1393);
t_1397 = __nm_cat(&*(t_1395), &*(t_1396));
r_1398 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1397)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1398;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e510a056::C0(__f0) => {
v_1399 = __f0.clone();
t_1400 = { let mut __t = v_1362; let __v = v_1399; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1402 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_1400)) };
}
__nm_Tstrata_types_Result_e510a056::C1(__f0) => {
v_1401 = __f0.clone();
r_1402 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C1(v_1401)) };
}
_ => {
__nm_trap();
}
}
}
r_1404 = r_1402;
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
v_1403 = __f0.clone();
r_1404 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C1(v_1403)) };
}
_ => {
__nm_trap();
}
}
}
t_1357 = r_1404;
t_1359 = (t_1359).wrapping_add(1u64);
}
{ let __nm_s = t_1357;
match &*__nm_s.v {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
v_1405 = __f0.clone();
t_1406 = { (Arc::new(move |_a0: Tstrata_types_EventKind| -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering> { k_strata_types_EventKind_cmp_9d83016f(_a0) }) as Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>) };
t_1407 = k_std_set_of_array_3ee1c7aa_u(t_1406, v_1405);
t_1408 = k_std_set_elements_0b8e40ca(t_1407);
t_1409 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C1(t_1408)) };
r_1411 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_1409)) };
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
v_1410 = __f0.clone();
r_1411 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C1(v_1410)) };
}
_ => {
__nm_trap();
}
}
}
r_1412 = r_1411;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1412;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c0ed982e::C0(__f0) => {
v_1413 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_1414 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
r_1445 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_1414)) };
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1415 = __f0.clone();
t_1416 = Arc::new(Vec::<Arc<str>>::new());
t_1417 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_1416)) };
t_1418 = t_1417;
t_1420 = 0u64;
t_1421 = (v_1415.len() as u64);
'l_L_1422: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1420) >= (t_1421)) as u8)) != 0 {
break 'l_L_1422;
} else {
}
t_1419 = v_1415[__nm_ix(t_1420)].clone();
{ let __nm_s = t_1418;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_1423 = __f0.clone();
t_1424 = k_std_str_char_len_96e96389(t_1419.clone());
t_1425 = Big::S(0i64);
t_1426 = __nm_beq(t_1424, t_1425);
t_1427 = Big::S(96i64);
t_1428 = k_std_str_char_len_96e96389(t_1419.clone());
t_1429 = __nm_blt(t_1427, t_1428);
t_1430 = ((t_1426) | (t_1429));
if (t_1430) != 0 {
r_1431 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("a transition name is one to 96 characters"))) };
} else {
r_1431 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1419)) };
}
{ let __nm_s = r_1431;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1432 = __f0.clone();
t_1433 = { let mut __t = v_1423; let __v = v_1432; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1435 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_1433)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1434 = __f0.clone();
r_1435 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1434)) };
}
_ => {
__nm_trap();
}
}
}
r_1437 = r_1435;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_1436 = __f0.clone();
r_1437 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1436)) };
}
_ => {
__nm_trap();
}
}
}
t_1418 = r_1437;
t_1420 = (t_1420).wrapping_add(1u64);
}
{ let __nm_s = t_1418;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_1438 = __f0.clone();
t_1439 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1440 = k_std_set_of_array_7ceb5b19_u(t_1439, v_1438);
t_1441 = k_std_set_elements_d9bfcab4(t_1440);
t_1442 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_1441)) };
r_1444 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_1442)) };
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_1443 = __f0.clone();
r_1444 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C1(v_1443)) };
}
_ => {
__nm_trap();
}
}
}
r_1445 = r_1444;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1445;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ec18d034::C0(__f0) => {
v_1446 = __f0.clone();
t_1447 = Tstrata_types_Selector { f_0: v_1351, f_1: v_1413, f_2: v_1285, f_3: v_1320, f_4: v_1446 };
r_1449 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C0(t_1447)) };
}
__nm_Tstrata_types_Result_ec18d034::C1(__f0) => {
v_1448 = __f0.clone();
r_1449 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1448)) };
}
_ => {
__nm_trap();
}
}
}
r_1451 = r_1449;
}
__nm_Tstrata_types_Result_c0ed982e::C1(__f0) => {
v_1450 = __f0.clone();
r_1451 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1450)) };
}
_ => {
__nm_trap();
}
}
}
r_1453 = r_1451;
}
__nm_Tstrata_types_Result_b7cb754b::C1(__f0) => {
v_1452 = __f0.clone();
r_1453 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1452)) };
}
_ => {
__nm_trap();
}
}
}
r_1455 = r_1453;
}
__nm_Tstrata_types_Result_35f0b83f::C1(__f0) => {
v_1454 = __f0.clone();
r_1455 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1454)) };
}
_ => {
__nm_trap();
}
}
}
r_1457 = r_1455;
}
__nm_Tstrata_types_Result_31c6ac90::C1(__f0) => {
v_1456 = __f0.clone();
r_1457 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1456)) };
}
_ => {
__nm_trap();
}
}
}
return r_1457;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_420(mut a0: u8) -> u8 {
let mut t_421: Big = Big::default();
let mut t_422: Big = Big::default();
let mut t_423: u8 = 0u8;
let mut t_424: Big = Big::default();
let mut t_425: Big = Big::default();
let mut t_426: u8 = 0u8;
let mut t_427: u8 = 0u8;
let mut t_428: Big = Big::default();
let mut t_429: Big = Big::default();
let mut t_430: u8 = 0u8;
let mut t_431: Big = Big::default();
let mut t_432: Big = Big::default();
let mut t_433: u8 = 0u8;
let mut t_434: u8 = 0u8;
let mut t_435: u8 = 0u8;
let mut t_436: Big = Big::default();
let mut t_437: Big = Big::default();
let mut t_438: u8 = 0u8;
let mut t_439: Big = Big::default();
let mut t_440: Big = Big::default();
let mut t_441: u8 = 0u8;
let mut t_442: u8 = 0u8;
t_421 = Big::S(48i64);
t_422 = __nm_bofu(((a0) as u128));
t_423 = __nm_ble(t_421, t_422);
t_424 = __nm_bofu(((a0) as u128));
t_425 = Big::S(57i64);
t_426 = __nm_ble(t_424, t_425);
t_427 = ((t_423) & (t_426));
t_428 = Big::S(65i64);
t_429 = __nm_bofu(((a0) as u128));
t_430 = __nm_ble(t_428, t_429);
t_431 = __nm_bofu(((a0) as u128));
t_432 = Big::S(70i64);
t_433 = __nm_ble(t_431, t_432);
t_434 = ((t_430) & (t_433));
t_435 = ((t_427) | (t_434));
t_436 = Big::S(97i64);
t_437 = __nm_bofu(((a0) as u128));
t_438 = __nm_ble(t_436, t_437);
t_439 = __nm_bofu(((a0) as u128));
t_440 = Big::S(102i64);
t_441 = __nm_ble(t_439, t_440);
t_442 = ((t_438) & (t_441));
return ((t_435) | (t_442));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_868(mut a0: u8) -> u8 {
let mut t_869: Big = Big::default();
let mut t_870: Big = Big::default();
let mut t_871: u8 = 0u8;
let mut t_872: Big = Big::default();
let mut t_873: Big = Big::default();
let mut t_874: u8 = 0u8;
let mut t_875: u8 = 0u8;
let mut t_876: Big = Big::default();
let mut t_877: Big = Big::default();
let mut t_878: u8 = 0u8;
let mut t_879: Big = Big::default();
let mut t_880: Big = Big::default();
let mut t_881: u8 = 0u8;
let mut t_882: u8 = 0u8;
let mut t_883: u8 = 0u8;
let mut t_884: Big = Big::default();
let mut t_885: Big = Big::default();
let mut t_886: u8 = 0u8;
let mut t_887: Big = Big::default();
let mut t_888: Big = Big::default();
let mut t_889: u8 = 0u8;
let mut t_890: u8 = 0u8;
t_869 = Big::S(48i64);
t_870 = __nm_bofu(((a0) as u128));
t_871 = __nm_ble(t_869, t_870);
t_872 = __nm_bofu(((a0) as u128));
t_873 = Big::S(57i64);
t_874 = __nm_ble(t_872, t_873);
t_875 = ((t_871) & (t_874));
t_876 = Big::S(65i64);
t_877 = __nm_bofu(((a0) as u128));
t_878 = __nm_ble(t_876, t_877);
t_879 = __nm_bofu(((a0) as u128));
t_880 = Big::S(70i64);
t_881 = __nm_ble(t_879, t_880);
t_882 = ((t_878) & (t_881));
t_883 = ((t_875) | (t_882));
t_884 = Big::S(97i64);
t_885 = __nm_bofu(((a0) as u128));
t_886 = __nm_ble(t_884, t_885);
t_887 = __nm_bofu(((a0) as u128));
t_888 = Big::S(102i64);
t_889 = __nm_ble(t_887, t_888);
t_890 = ((t_886) & (t_889));
return ((t_883) | (t_890));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u(mut a0: Tstd_Option_fc93d43d, mut a1: Tstd_Option_fc93d43d, mut a2: Tstd_Option_fc93d43d, mut a3: Tstd_Option_fc93d43d, mut a4: Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395 {
let mut t_0: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut v_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut t_7: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_40: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_41: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_42: u8 = 0u8;
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: u64 = 0u64;
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: u64 = 0u64;
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: u64 = 0u64;
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: u64 = 0u64;
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: u64 = 0u64;
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut r_81: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut t_84: u8 = 0u8;
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: u8 = 0u8;
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: u8 = 0u8;
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: u8 = 0u8;
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: u8 = 0u8;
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
let mut t_135: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: Big = Big::default();
let mut t_139: u64 = 0u64;
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Big = Big::default();
let mut t_142: Big = Big::default();
let mut t_143: Big = Big::default();
let mut t_144: u64 = 0u64;
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Big = Big::default();
let mut t_148: Big = Big::default();
let mut t_149: Big = Big::default();
let mut t_150: u64 = 0u64;
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Big = Big::default();
let mut t_154: Big = Big::default();
let mut t_155: Big = Big::default();
let mut t_156: u64 = 0u64;
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Big = Big::default();
let mut t_160: Big = Big::default();
let mut t_161: Big = Big::default();
let mut t_162: u64 = 0u64;
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_166: u8 = 0u8;
let mut t_167: Big = Big::default();
let mut t_168: Big = Big::default();
let mut t_169: Big = Big::default();
let mut t_170: u64 = 0u64;
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Big = Big::default();
let mut t_173: Big = Big::default();
let mut t_174: Big = Big::default();
let mut t_175: u64 = 0u64;
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: Big = Big::default();
let mut t_181: u64 = 0u64;
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Big = Big::default();
let mut t_185: Big = Big::default();
let mut t_186: Big = Big::default();
let mut t_187: u64 = 0u64;
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Big = Big::default();
let mut t_191: Big = Big::default();
let mut t_192: Big = Big::default();
let mut t_193: u64 = 0u64;
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: Big = Big::default();
let mut t_200: u64 = 0u64;
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Big = Big::default();
let mut t_204: Big = Big::default();
let mut t_205: Big = Big::default();
let mut t_206: u64 = 0u64;
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: Big = Big::default();
let mut t_211: u64 = 0u64;
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Big = Big::default();
let mut t_215: Big = Big::default();
let mut t_216: Big = Big::default();
let mut t_217: u64 = 0u64;
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Big = Big::default();
let mut t_221: Big = Big::default();
let mut t_222: Big = Big::default();
let mut t_223: u64 = 0u64;
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Big = Big::default();
let mut t_227: Big = Big::default();
let mut t_228: Big = Big::default();
let mut t_229: u64 = 0u64;
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Big = Big::default();
let mut t_234: Big = Big::default();
let mut t_235: Big = Big::default();
let mut t_236: u64 = 0u64;
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Big = Big::default();
let mut t_241: Big = Big::default();
let mut t_242: Big = Big::default();
let mut t_243: u64 = 0u64;
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Big = Big::default();
let mut t_246: Big = Big::default();
let mut t_247: Big = Big::default();
let mut t_248: u64 = 0u64;
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Big = Big::default();
let mut t_252: Big = Big::default();
let mut t_253: Big = Big::default();
let mut t_254: u64 = 0u64;
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Big = Big::default();
let mut t_258: Big = Big::default();
let mut t_259: Big = Big::default();
let mut t_260: u64 = 0u64;
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Big = Big::default();
let mut t_264: Big = Big::default();
let mut t_265: Big = Big::default();
let mut t_266: u64 = 0u64;
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Big = Big::default();
let mut t_271: Big = Big::default();
let mut t_272: Big = Big::default();
let mut t_273: u64 = 0u64;
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Big = Big::default();
let mut t_278: Big = Big::default();
let mut t_279: Big = Big::default();
let mut t_280: u64 = 0u64;
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Big = Big::default();
let mut t_283: Big = Big::default();
let mut t_284: Big = Big::default();
let mut t_285: u64 = 0u64;
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Big = Big::default();
let mut t_289: Big = Big::default();
let mut t_290: Big = Big::default();
let mut t_291: u64 = 0u64;
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Big = Big::default();
let mut t_295: Big = Big::default();
let mut t_296: Big = Big::default();
let mut t_297: u64 = 0u64;
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Big = Big::default();
let mut t_301: Big = Big::default();
let mut t_302: Big = Big::default();
let mut t_303: u64 = 0u64;
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Big = Big::default();
let mut t_308: Big = Big::default();
let mut t_309: Big = Big::default();
let mut t_310: u64 = 0u64;
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Big = Big::default();
let mut t_315: Big = Big::default();
let mut t_316: Big = Big::default();
let mut t_317: u64 = 0u64;
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Big = Big::default();
let mut t_320: Big = Big::default();
let mut t_321: Big = Big::default();
let mut t_322: u64 = 0u64;
let mut t_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut t_325: Big = Big::default();
let mut t_326: Big = Big::default();
let mut t_327: Big = Big::default();
let mut t_328: u64 = 0u64;
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut t_331: Big = Big::default();
let mut t_332: Big = Big::default();
let mut t_333: Big = Big::default();
let mut t_334: u64 = 0u64;
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Arc<str> = Arc::<str>::from("");
let mut t_337: Big = Big::default();
let mut t_338: Big = Big::default();
let mut t_339: Big = Big::default();
let mut t_340: u64 = 0u64;
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut t_342: Arc<str> = Arc::<str>::from("");
let mut t_343: Arc<str> = Arc::<str>::from("");
let mut t_344: Big = Big::default();
let mut t_345: Big = Big::default();
let mut t_346: Big = Big::default();
let mut t_347: u64 = 0u64;
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut r_350: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_351: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_352: Big = Big::default();
let mut t_353: Big = Big::default();
let mut t_354: u8 = 0u8;
let mut t_355: Big = Big::default();
let mut t_356: Big = Big::default();
let mut t_357: u8 = 0u8;
let mut t_358: Big = Big::default();
let mut t_359: Big = Big::default();
let mut t_360: u8 = 0u8;
let mut t_361: Big = Big::default();
let mut t_362: Big = Big::default();
let mut t_363: u8 = 0u8;
let mut t_364: Big = Big::default();
let mut t_365: Big = Big::default();
let mut t_366: u8 = 0u8;
let mut t_367: u8 = 0u8;
let mut t_368: Big = Big::default();
let mut t_369: Big = Big::default();
let mut t_370: Big = Big::default();
let mut t_371: u64 = 0u64;
let mut t_372: Arc<str> = Arc::<str>::from("");
let mut t_373: Big = Big::default();
let mut t_374: Big = Big::default();
let mut t_375: u8 = 0u8;
let mut t_376: Big = Big::default();
let mut t_377: Big = Big::default();
let mut t_378: u8 = 0u8;
let mut t_379: Big = Big::default();
let mut t_380: Big = Big::default();
let mut t_381: Big = Big::default();
let mut t_382: u64 = 0u64;
let mut t_383: Arc<str> = Arc::<str>::from("");
let mut t_384: Big = Big::default();
let mut t_385: Big = Big::default();
let mut t_386: u8 = 0u8;
let mut t_387: Big = Big::default();
let mut t_388: Big = Big::default();
let mut t_389: u8 = 0u8;
let mut t_390: u8 = 0u8;
let mut t_391: Big = Big::default();
let mut t_392: Big = Big::default();
let mut t_393: Big = Big::default();
let mut t_394: u64 = 0u64;
let mut t_395: Arc<str> = Arc::<str>::from("");
let mut t_396: Big = Big::default();
let mut t_397: Big = Big::default();
let mut t_398: u8 = 0u8;
let mut t_399: Big = Big::default();
let mut t_400: Big = Big::default();
let mut t_401: u8 = 0u8;
let mut t_402: u8 = 0u8;
let mut t_403: Big = Big::default();
let mut t_404: Big = Big::default();
let mut t_405: Big = Big::default();
let mut t_406: u64 = 0u64;
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Big = Big::default();
let mut t_409: Big = Big::default();
let mut t_410: u8 = 0u8;
let mut t_411: Big = Big::default();
let mut t_412: Big = Big::default();
let mut t_413: u8 = 0u8;
let mut t_414: u8 = 0u8;
let mut t_438: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_439: Big = Big::default();
let mut t_440: Big = Big::default();
let mut t_441: Big = Big::default();
let mut t_442: u64 = 0u64;
let mut t_443: Arc<str> = Arc::<str>::from("");
let mut t_444: Big = Big::default();
let mut t_445: Big = Big::default();
let mut t_446: Big = Big::default();
let mut t_447: u64 = 0u64;
let mut t_448: Arc<str> = Arc::<str>::from("");
let mut t_449: Big = Big::default();
let mut t_450: Big = Big::default();
let mut t_451: Big = Big::default();
let mut t_452: u64 = 0u64;
let mut t_453: Arc<str> = Arc::<str>::from("");
let mut t_454: Big = Big::default();
let mut t_455: Big = Big::default();
let mut t_456: Big = Big::default();
let mut t_457: u64 = 0u64;
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_459: Arc<str> = Arc::<str>::from("");
let mut t_460: Big = Big::default();
let mut t_461: Big = Big::default();
let mut t_462: Big = Big::default();
let mut t_463: u64 = 0u64;
let mut t_464: Arc<str> = Arc::<str>::from("");
let mut t_465: Big = Big::default();
let mut t_466: Big = Big::default();
let mut t_467: Big = Big::default();
let mut t_468: u64 = 0u64;
let mut t_469: Arc<str> = Arc::<str>::from("");
let mut t_470: Arc<str> = Arc::<str>::from("");
let mut t_471: Big = Big::default();
let mut t_472: Big = Big::default();
let mut t_473: Big = Big::default();
let mut t_474: u64 = 0u64;
let mut t_475: Arc<str> = Arc::<str>::from("");
let mut t_476: Big = Big::default();
let mut t_477: Big = Big::default();
let mut t_478: Big = Big::default();
let mut t_479: u64 = 0u64;
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Arc<str> = Arc::<str>::from("");
let mut t_482: Big = Big::default();
let mut t_483: Big = Big::default();
let mut t_484: Big = Big::default();
let mut t_485: u64 = 0u64;
let mut t_486: Arc<str> = Arc::<str>::from("");
let mut t_487: Big = Big::default();
let mut t_488: Big = Big::default();
let mut t_489: Big = Big::default();
let mut t_490: u64 = 0u64;
let mut t_491: Arc<str> = Arc::<str>::from("");
let mut t_492: Arc<str> = Arc::<str>::from("");
let mut t_493: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_494: u8 = 0u8;
let mut t_495: Big = Big::default();
let mut t_496: Big = Big::default();
let mut t_497: Big = Big::default();
let mut t_498: u64 = 0u64;
let mut t_499: Arc<str> = Arc::<str>::from("");
let mut t_500: Big = Big::default();
let mut t_501: Big = Big::default();
let mut t_502: Big = Big::default();
let mut t_503: u64 = 0u64;
let mut t_504: Arc<str> = Arc::<str>::from("");
let mut t_505: Big = Big::default();
let mut t_506: Big = Big::default();
let mut t_507: Big = Big::default();
let mut t_508: u64 = 0u64;
let mut t_509: Arc<str> = Arc::<str>::from("");
let mut t_510: Big = Big::default();
let mut t_511: Big = Big::default();
let mut t_512: Big = Big::default();
let mut t_513: u64 = 0u64;
let mut t_514: Arc<str> = Arc::<str>::from("");
let mut t_515: Arc<str> = Arc::<str>::from("");
let mut t_516: Big = Big::default();
let mut t_517: Big = Big::default();
let mut t_518: Big = Big::default();
let mut t_519: u64 = 0u64;
let mut t_520: Arc<str> = Arc::<str>::from("");
let mut t_521: Big = Big::default();
let mut t_522: Big = Big::default();
let mut t_523: Big = Big::default();
let mut t_524: u64 = 0u64;
let mut t_525: Arc<str> = Arc::<str>::from("");
let mut t_526: Arc<str> = Arc::<str>::from("");
let mut t_527: Big = Big::default();
let mut t_528: Big = Big::default();
let mut t_529: Big = Big::default();
let mut t_530: u64 = 0u64;
let mut t_531: Arc<str> = Arc::<str>::from("");
let mut t_532: Big = Big::default();
let mut t_533: Big = Big::default();
let mut t_534: Big = Big::default();
let mut t_535: u64 = 0u64;
let mut t_536: Arc<str> = Arc::<str>::from("");
let mut t_537: Arc<str> = Arc::<str>::from("");
let mut t_538: Big = Big::default();
let mut t_539: Big = Big::default();
let mut t_540: Big = Big::default();
let mut t_541: u64 = 0u64;
let mut t_542: Arc<str> = Arc::<str>::from("");
let mut t_543: Big = Big::default();
let mut t_544: Big = Big::default();
let mut t_545: Big = Big::default();
let mut t_546: u64 = 0u64;
let mut t_547: Arc<str> = Arc::<str>::from("");
let mut t_548: Arc<str> = Arc::<str>::from("");
let mut t_549: Arc<str> = Arc::<str>::from("");
let mut t_550: Big = Big::default();
let mut t_551: Big = Big::default();
let mut t_552: Big = Big::default();
let mut t_553: u64 = 0u64;
let mut t_554: Arc<str> = Arc::<str>::from("");
let mut t_555: Arc<str> = Arc::<str>::from("");
let mut t_556: Big = Big::default();
let mut t_557: Big = Big::default();
let mut t_558: Big = Big::default();
let mut t_559: u64 = 0u64;
let mut t_560: Arc<str> = Arc::<str>::from("");
let mut t_561: Big = Big::default();
let mut t_562: Big = Big::default();
let mut t_563: Big = Big::default();
let mut t_564: u64 = 0u64;
let mut t_565: Arc<str> = Arc::<str>::from("");
let mut t_566: Big = Big::default();
let mut t_567: Big = Big::default();
let mut t_568: Big = Big::default();
let mut t_569: u64 = 0u64;
let mut t_570: Arc<str> = Arc::<str>::from("");
let mut t_571: Big = Big::default();
let mut t_572: Big = Big::default();
let mut t_573: Big = Big::default();
let mut t_574: u64 = 0u64;
let mut t_575: Arc<str> = Arc::<str>::from("");
let mut t_576: Arc<str> = Arc::<str>::from("");
let mut t_577: Big = Big::default();
let mut t_578: Big = Big::default();
let mut t_579: Big = Big::default();
let mut t_580: u64 = 0u64;
let mut t_581: Arc<str> = Arc::<str>::from("");
let mut t_582: Big = Big::default();
let mut t_583: Big = Big::default();
let mut t_584: Big = Big::default();
let mut t_585: u64 = 0u64;
let mut t_586: Arc<str> = Arc::<str>::from("");
let mut t_587: Arc<str> = Arc::<str>::from("");
let mut t_588: Big = Big::default();
let mut t_589: Big = Big::default();
let mut t_590: Big = Big::default();
let mut t_591: u64 = 0u64;
let mut t_592: Arc<str> = Arc::<str>::from("");
let mut t_593: Big = Big::default();
let mut t_594: Big = Big::default();
let mut t_595: Big = Big::default();
let mut t_596: u64 = 0u64;
let mut t_597: Arc<str> = Arc::<str>::from("");
let mut t_598: Arc<str> = Arc::<str>::from("");
let mut t_599: Big = Big::default();
let mut t_600: Big = Big::default();
let mut t_601: Big = Big::default();
let mut t_602: u64 = 0u64;
let mut t_603: Arc<str> = Arc::<str>::from("");
let mut t_604: Big = Big::default();
let mut t_605: Big = Big::default();
let mut t_606: Big = Big::default();
let mut t_607: u64 = 0u64;
let mut t_608: Arc<str> = Arc::<str>::from("");
let mut t_609: Arc<str> = Arc::<str>::from("");
let mut t_610: Arc<str> = Arc::<str>::from("");
let mut t_611: Big = Big::default();
let mut t_612: Big = Big::default();
let mut t_613: Big = Big::default();
let mut t_614: u64 = 0u64;
let mut t_615: Arc<str> = Arc::<str>::from("");
let mut t_616: Arc<str> = Arc::<str>::from("");
let mut t_617: Arc<str> = Arc::<str>::from("");
let mut t_618: Big = Big::default();
let mut t_619: Big = Big::default();
let mut t_620: Big = Big::default();
let mut t_621: u64 = 0u64;
let mut t_622: Arc<str> = Arc::<str>::from("");
let mut t_623: Big = Big::default();
let mut t_624: Big = Big::default();
let mut t_625: Big = Big::default();
let mut t_626: u64 = 0u64;
let mut t_627: Arc<str> = Arc::<str>::from("");
let mut t_628: Big = Big::default();
let mut t_629: Big = Big::default();
let mut t_630: Big = Big::default();
let mut t_631: u64 = 0u64;
let mut t_632: Arc<str> = Arc::<str>::from("");
let mut t_633: Big = Big::default();
let mut t_634: Big = Big::default();
let mut t_635: Big = Big::default();
let mut t_636: u64 = 0u64;
let mut t_637: Arc<str> = Arc::<str>::from("");
let mut t_638: Arc<str> = Arc::<str>::from("");
let mut t_639: Big = Big::default();
let mut t_640: Big = Big::default();
let mut t_641: Big = Big::default();
let mut t_642: u64 = 0u64;
let mut t_643: Arc<str> = Arc::<str>::from("");
let mut t_644: Big = Big::default();
let mut t_645: Big = Big::default();
let mut t_646: Big = Big::default();
let mut t_647: u64 = 0u64;
let mut t_648: Arc<str> = Arc::<str>::from("");
let mut t_649: Arc<str> = Arc::<str>::from("");
let mut t_650: Big = Big::default();
let mut t_651: Big = Big::default();
let mut t_652: Big = Big::default();
let mut t_653: u64 = 0u64;
let mut t_654: Arc<str> = Arc::<str>::from("");
let mut t_655: Big = Big::default();
let mut t_656: Big = Big::default();
let mut t_657: Big = Big::default();
let mut t_658: u64 = 0u64;
let mut t_659: Arc<str> = Arc::<str>::from("");
let mut t_660: Arc<str> = Arc::<str>::from("");
let mut t_661: Big = Big::default();
let mut t_662: Big = Big::default();
let mut t_663: Big = Big::default();
let mut t_664: u64 = 0u64;
let mut t_665: Arc<str> = Arc::<str>::from("");
let mut t_666: Big = Big::default();
let mut t_667: Big = Big::default();
let mut t_668: Big = Big::default();
let mut t_669: u64 = 0u64;
let mut t_670: Arc<str> = Arc::<str>::from("");
let mut t_671: Arc<str> = Arc::<str>::from("");
let mut t_672: Arc<str> = Arc::<str>::from("");
let mut t_673: Big = Big::default();
let mut t_674: Big = Big::default();
let mut t_675: Big = Big::default();
let mut t_676: u64 = 0u64;
let mut t_677: Arc<str> = Arc::<str>::from("");
let mut t_678: Arc<str> = Arc::<str>::from("");
let mut t_679: Arc<str> = Arc::<str>::from("");
let mut t_680: Big = Big::default();
let mut t_681: Big = Big::default();
let mut t_682: Big = Big::default();
let mut t_683: u64 = 0u64;
let mut t_684: Arc<str> = Arc::<str>::from("");
let mut t_685: Big = Big::default();
let mut t_686: Big = Big::default();
let mut t_687: Big = Big::default();
let mut t_688: u64 = 0u64;
let mut t_689: Arc<str> = Arc::<str>::from("");
let mut t_690: Big = Big::default();
let mut t_691: Big = Big::default();
let mut t_692: Big = Big::default();
let mut t_693: u64 = 0u64;
let mut t_694: Arc<str> = Arc::<str>::from("");
let mut t_695: Big = Big::default();
let mut t_696: Big = Big::default();
let mut t_697: Big = Big::default();
let mut t_698: u64 = 0u64;
let mut t_699: Arc<str> = Arc::<str>::from("");
let mut t_700: Arc<str> = Arc::<str>::from("");
let mut t_701: Big = Big::default();
let mut t_702: Big = Big::default();
let mut t_703: Big = Big::default();
let mut t_704: u64 = 0u64;
let mut t_705: Arc<str> = Arc::<str>::from("");
let mut t_706: Big = Big::default();
let mut t_707: Big = Big::default();
let mut t_708: Big = Big::default();
let mut t_709: u64 = 0u64;
let mut t_710: Arc<str> = Arc::<str>::from("");
let mut t_711: Arc<str> = Arc::<str>::from("");
let mut t_712: Big = Big::default();
let mut t_713: Big = Big::default();
let mut t_714: Big = Big::default();
let mut t_715: u64 = 0u64;
let mut t_716: Arc<str> = Arc::<str>::from("");
let mut t_717: Big = Big::default();
let mut t_718: Big = Big::default();
let mut t_719: Big = Big::default();
let mut t_720: u64 = 0u64;
let mut t_721: Arc<str> = Arc::<str>::from("");
let mut t_722: Arc<str> = Arc::<str>::from("");
let mut t_723: Big = Big::default();
let mut t_724: Big = Big::default();
let mut t_725: Big = Big::default();
let mut t_726: u64 = 0u64;
let mut t_727: Arc<str> = Arc::<str>::from("");
let mut t_728: Big = Big::default();
let mut t_729: Big = Big::default();
let mut t_730: Big = Big::default();
let mut t_731: u64 = 0u64;
let mut t_732: Arc<str> = Arc::<str>::from("");
let mut t_733: Arc<str> = Arc::<str>::from("");
let mut t_734: Arc<str> = Arc::<str>::from("");
let mut t_735: Big = Big::default();
let mut t_736: Big = Big::default();
let mut t_737: Big = Big::default();
let mut t_738: u64 = 0u64;
let mut t_739: Arc<str> = Arc::<str>::from("");
let mut t_740: Arc<str> = Arc::<str>::from("");
let mut t_741: Arc<str> = Arc::<str>::from("");
let mut t_742: Big = Big::default();
let mut t_743: Big = Big::default();
let mut t_744: Big = Big::default();
let mut t_745: u64 = 0u64;
let mut t_746: Arc<str> = Arc::<str>::from("");
let mut t_747: Big = Big::default();
let mut t_748: Big = Big::default();
let mut t_749: Big = Big::default();
let mut t_750: u64 = 0u64;
let mut t_751: Arc<str> = Arc::<str>::from("");
let mut t_752: Big = Big::default();
let mut t_753: Big = Big::default();
let mut t_754: Big = Big::default();
let mut t_755: u64 = 0u64;
let mut t_756: Arc<str> = Arc::<str>::from("");
let mut t_757: Big = Big::default();
let mut t_758: Big = Big::default();
let mut t_759: Big = Big::default();
let mut t_760: u64 = 0u64;
let mut t_761: Arc<str> = Arc::<str>::from("");
let mut t_762: Arc<str> = Arc::<str>::from("");
let mut t_763: Big = Big::default();
let mut t_764: Big = Big::default();
let mut t_765: Big = Big::default();
let mut t_766: u64 = 0u64;
let mut t_767: Arc<str> = Arc::<str>::from("");
let mut t_768: Big = Big::default();
let mut t_769: Big = Big::default();
let mut t_770: Big = Big::default();
let mut t_771: u64 = 0u64;
let mut t_772: Arc<str> = Arc::<str>::from("");
let mut t_773: Arc<str> = Arc::<str>::from("");
let mut t_774: Big = Big::default();
let mut t_775: Big = Big::default();
let mut t_776: Big = Big::default();
let mut t_777: u64 = 0u64;
let mut t_778: Arc<str> = Arc::<str>::from("");
let mut t_779: Big = Big::default();
let mut t_780: Big = Big::default();
let mut t_781: Big = Big::default();
let mut t_782: u64 = 0u64;
let mut t_783: Arc<str> = Arc::<str>::from("");
let mut t_784: Arc<str> = Arc::<str>::from("");
let mut t_785: Big = Big::default();
let mut t_786: Big = Big::default();
let mut t_787: Big = Big::default();
let mut t_788: u64 = 0u64;
let mut t_789: Arc<str> = Arc::<str>::from("");
let mut t_790: Big = Big::default();
let mut t_791: Big = Big::default();
let mut t_792: Big = Big::default();
let mut t_793: u64 = 0u64;
let mut t_794: Arc<str> = Arc::<str>::from("");
let mut t_795: Arc<str> = Arc::<str>::from("");
let mut t_796: Arc<str> = Arc::<str>::from("");
let mut t_797: Big = Big::default();
let mut t_798: Big = Big::default();
let mut t_799: Big = Big::default();
let mut t_800: u64 = 0u64;
let mut t_801: Arc<str> = Arc::<str>::from("");
let mut t_802: Arc<str> = Arc::<str>::from("");
let mut r_803: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_804: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_805: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_806: Big = Big::default();
let mut t_807: Big = Big::default();
let mut t_808: u8 = 0u8;
let mut t_809: Big = Big::default();
let mut t_810: Big = Big::default();
let mut t_811: Big = Big::default();
let mut t_812: u64 = 0u64;
let mut t_813: Arc<str> = Arc::<str>::from("");
let mut t_814: Arc<str> = Arc::<str>::from("");
let mut t_815: u8 = 0u8;
let mut t_816: Big = Big::default();
let mut t_817: Big = Big::default();
let mut t_818: Big = Big::default();
let mut t_819: u64 = 0u64;
let mut t_820: Arc<str> = Arc::<str>::from("");
let mut t_821: Big = Big::default();
let mut t_822: Big = Big::default();
let mut t_823: u8 = 0u8;
let mut t_824: Big = Big::default();
let mut t_825: Big = Big::default();
let mut t_826: u8 = 0u8;
let mut t_827: Big = Big::default();
let mut t_828: Big = Big::default();
let mut t_829: Big = Big::default();
let mut t_830: u64 = 0u64;
let mut t_831: Arc<str> = Arc::<str>::from("");
let mut t_832: Big = Big::default();
let mut t_833: Big = Big::default();
let mut t_834: u8 = 0u8;
let mut t_835: Big = Big::default();
let mut t_836: Big = Big::default();
let mut t_837: u8 = 0u8;
let mut t_838: u8 = 0u8;
let mut t_839: Big = Big::default();
let mut t_840: Big = Big::default();
let mut t_841: Big = Big::default();
let mut t_842: u64 = 0u64;
let mut t_843: Arc<str> = Arc::<str>::from("");
let mut t_844: Big = Big::default();
let mut t_845: Big = Big::default();
let mut t_846: u8 = 0u8;
let mut t_847: Big = Big::default();
let mut t_848: Big = Big::default();
let mut t_849: u8 = 0u8;
let mut t_850: u8 = 0u8;
let mut t_851: Big = Big::default();
let mut t_852: Big = Big::default();
let mut t_853: Big = Big::default();
let mut t_854: u64 = 0u64;
let mut t_855: Arc<str> = Arc::<str>::from("");
let mut t_856: Big = Big::default();
let mut t_857: Big = Big::default();
let mut t_858: u8 = 0u8;
let mut t_859: Big = Big::default();
let mut t_860: Big = Big::default();
let mut t_861: u8 = 0u8;
let mut t_862: u8 = 0u8;
let mut t_886: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_887: Big = Big::default();
let mut t_888: Big = Big::default();
let mut t_889: Big = Big::default();
let mut t_890: u64 = 0u64;
let mut t_891: Arc<str> = Arc::<str>::from("");
let mut t_892: Big = Big::default();
let mut t_893: Big = Big::default();
let mut t_894: Big = Big::default();
let mut t_895: u64 = 0u64;
let mut t_896: Arc<str> = Arc::<str>::from("");
let mut t_897: Big = Big::default();
let mut t_898: Big = Big::default();
let mut t_899: Big = Big::default();
let mut t_900: u64 = 0u64;
let mut t_901: Arc<str> = Arc::<str>::from("");
let mut t_902: Big = Big::default();
let mut t_903: Big = Big::default();
let mut t_904: Big = Big::default();
let mut t_905: u64 = 0u64;
let mut t_906: Arc<str> = Arc::<str>::from("");
let mut t_907: Arc<str> = Arc::<str>::from("");
let mut t_908: Big = Big::default();
let mut t_909: Big = Big::default();
let mut t_910: Big = Big::default();
let mut t_911: u64 = 0u64;
let mut t_912: Arc<str> = Arc::<str>::from("");
let mut t_913: Big = Big::default();
let mut t_914: Big = Big::default();
let mut t_915: Big = Big::default();
let mut t_916: u64 = 0u64;
let mut t_917: Arc<str> = Arc::<str>::from("");
let mut t_918: Arc<str> = Arc::<str>::from("");
let mut t_919: Big = Big::default();
let mut t_920: Big = Big::default();
let mut t_921: Big = Big::default();
let mut t_922: u64 = 0u64;
let mut t_923: Arc<str> = Arc::<str>::from("");
let mut t_924: Big = Big::default();
let mut t_925: Big = Big::default();
let mut t_926: Big = Big::default();
let mut t_927: u64 = 0u64;
let mut t_928: Arc<str> = Arc::<str>::from("");
let mut t_929: Arc<str> = Arc::<str>::from("");
let mut t_930: Big = Big::default();
let mut t_931: Big = Big::default();
let mut t_932: Big = Big::default();
let mut t_933: u64 = 0u64;
let mut t_934: Arc<str> = Arc::<str>::from("");
let mut t_935: Big = Big::default();
let mut t_936: Big = Big::default();
let mut t_937: Big = Big::default();
let mut t_938: u64 = 0u64;
let mut t_939: Arc<str> = Arc::<str>::from("");
let mut t_940: Arc<str> = Arc::<str>::from("");
let mut t_941: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_942: u8 = 0u8;
let mut t_943: Big = Big::default();
let mut t_944: Big = Big::default();
let mut t_945: Big = Big::default();
let mut t_946: u64 = 0u64;
let mut t_947: Arc<str> = Arc::<str>::from("");
let mut t_948: Big = Big::default();
let mut t_949: Big = Big::default();
let mut t_950: Big = Big::default();
let mut t_951: u64 = 0u64;
let mut t_952: Arc<str> = Arc::<str>::from("");
let mut t_953: Big = Big::default();
let mut t_954: Big = Big::default();
let mut t_955: Big = Big::default();
let mut t_956: u64 = 0u64;
let mut t_957: Arc<str> = Arc::<str>::from("");
let mut t_958: Big = Big::default();
let mut t_959: Big = Big::default();
let mut t_960: Big = Big::default();
let mut t_961: u64 = 0u64;
let mut t_962: Arc<str> = Arc::<str>::from("");
let mut t_963: Arc<str> = Arc::<str>::from("");
let mut t_964: Big = Big::default();
let mut t_965: Big = Big::default();
let mut t_966: Big = Big::default();
let mut t_967: u64 = 0u64;
let mut t_968: Arc<str> = Arc::<str>::from("");
let mut t_969: Big = Big::default();
let mut t_970: Big = Big::default();
let mut t_971: Big = Big::default();
let mut t_972: u64 = 0u64;
let mut t_973: Arc<str> = Arc::<str>::from("");
let mut t_974: Arc<str> = Arc::<str>::from("");
let mut t_975: Big = Big::default();
let mut t_976: Big = Big::default();
let mut t_977: Big = Big::default();
let mut t_978: u64 = 0u64;
let mut t_979: Arc<str> = Arc::<str>::from("");
let mut t_980: Big = Big::default();
let mut t_981: Big = Big::default();
let mut t_982: Big = Big::default();
let mut t_983: u64 = 0u64;
let mut t_984: Arc<str> = Arc::<str>::from("");
let mut t_985: Arc<str> = Arc::<str>::from("");
let mut t_986: Big = Big::default();
let mut t_987: Big = Big::default();
let mut t_988: Big = Big::default();
let mut t_989: u64 = 0u64;
let mut t_990: Arc<str> = Arc::<str>::from("");
let mut t_991: Big = Big::default();
let mut t_992: Big = Big::default();
let mut t_993: Big = Big::default();
let mut t_994: u64 = 0u64;
let mut t_995: Arc<str> = Arc::<str>::from("");
let mut t_996: Arc<str> = Arc::<str>::from("");
let mut t_997: Arc<str> = Arc::<str>::from("");
let mut t_998: Big = Big::default();
let mut t_999: Big = Big::default();
let mut t_1000: Big = Big::default();
let mut t_1001: u64 = 0u64;
let mut t_1002: Arc<str> = Arc::<str>::from("");
let mut t_1003: Arc<str> = Arc::<str>::from("");
let mut t_1004: Big = Big::default();
let mut t_1005: Big = Big::default();
let mut t_1006: Big = Big::default();
let mut t_1007: u64 = 0u64;
let mut t_1008: Arc<str> = Arc::<str>::from("");
let mut t_1009: Big = Big::default();
let mut t_1010: Big = Big::default();
let mut t_1011: Big = Big::default();
let mut t_1012: u64 = 0u64;
let mut t_1013: Arc<str> = Arc::<str>::from("");
let mut t_1014: Big = Big::default();
let mut t_1015: Big = Big::default();
let mut t_1016: Big = Big::default();
let mut t_1017: u64 = 0u64;
let mut t_1018: Arc<str> = Arc::<str>::from("");
let mut t_1019: Big = Big::default();
let mut t_1020: Big = Big::default();
let mut t_1021: Big = Big::default();
let mut t_1022: u64 = 0u64;
let mut t_1023: Arc<str> = Arc::<str>::from("");
let mut t_1024: Arc<str> = Arc::<str>::from("");
let mut t_1025: Big = Big::default();
let mut t_1026: Big = Big::default();
let mut t_1027: Big = Big::default();
let mut t_1028: u64 = 0u64;
let mut t_1029: Arc<str> = Arc::<str>::from("");
let mut t_1030: Big = Big::default();
let mut t_1031: Big = Big::default();
let mut t_1032: Big = Big::default();
let mut t_1033: u64 = 0u64;
let mut t_1034: Arc<str> = Arc::<str>::from("");
let mut t_1035: Arc<str> = Arc::<str>::from("");
let mut t_1036: Big = Big::default();
let mut t_1037: Big = Big::default();
let mut t_1038: Big = Big::default();
let mut t_1039: u64 = 0u64;
let mut t_1040: Arc<str> = Arc::<str>::from("");
let mut t_1041: Big = Big::default();
let mut t_1042: Big = Big::default();
let mut t_1043: Big = Big::default();
let mut t_1044: u64 = 0u64;
let mut t_1045: Arc<str> = Arc::<str>::from("");
let mut t_1046: Arc<str> = Arc::<str>::from("");
let mut t_1047: Big = Big::default();
let mut t_1048: Big = Big::default();
let mut t_1049: Big = Big::default();
let mut t_1050: u64 = 0u64;
let mut t_1051: Arc<str> = Arc::<str>::from("");
let mut t_1052: Big = Big::default();
let mut t_1053: Big = Big::default();
let mut t_1054: Big = Big::default();
let mut t_1055: u64 = 0u64;
let mut t_1056: Arc<str> = Arc::<str>::from("");
let mut t_1057: Arc<str> = Arc::<str>::from("");
let mut t_1058: Arc<str> = Arc::<str>::from("");
let mut t_1059: Big = Big::default();
let mut t_1060: Big = Big::default();
let mut t_1061: Big = Big::default();
let mut t_1062: u64 = 0u64;
let mut t_1063: Arc<str> = Arc::<str>::from("");
let mut t_1064: Arc<str> = Arc::<str>::from("");
let mut t_1065: Arc<str> = Arc::<str>::from("");
let mut t_1066: Big = Big::default();
let mut t_1067: Big = Big::default();
let mut t_1068: Big = Big::default();
let mut t_1069: u64 = 0u64;
let mut t_1070: Arc<str> = Arc::<str>::from("");
let mut t_1071: Big = Big::default();
let mut t_1072: Big = Big::default();
let mut t_1073: Big = Big::default();
let mut t_1074: u64 = 0u64;
let mut t_1075: Arc<str> = Arc::<str>::from("");
let mut t_1076: Big = Big::default();
let mut t_1077: Big = Big::default();
let mut t_1078: Big = Big::default();
let mut t_1079: u64 = 0u64;
let mut t_1080: Arc<str> = Arc::<str>::from("");
let mut t_1081: Big = Big::default();
let mut t_1082: Big = Big::default();
let mut t_1083: Big = Big::default();
let mut t_1084: u64 = 0u64;
let mut t_1085: Arc<str> = Arc::<str>::from("");
let mut t_1086: Arc<str> = Arc::<str>::from("");
let mut t_1087: Big = Big::default();
let mut t_1088: Big = Big::default();
let mut t_1089: Big = Big::default();
let mut t_1090: u64 = 0u64;
let mut t_1091: Arc<str> = Arc::<str>::from("");
let mut t_1092: Big = Big::default();
let mut t_1093: Big = Big::default();
let mut t_1094: Big = Big::default();
let mut t_1095: u64 = 0u64;
let mut t_1096: Arc<str> = Arc::<str>::from("");
let mut t_1097: Arc<str> = Arc::<str>::from("");
let mut t_1098: Big = Big::default();
let mut t_1099: Big = Big::default();
let mut t_1100: Big = Big::default();
let mut t_1101: u64 = 0u64;
let mut t_1102: Arc<str> = Arc::<str>::from("");
let mut t_1103: Big = Big::default();
let mut t_1104: Big = Big::default();
let mut t_1105: Big = Big::default();
let mut t_1106: u64 = 0u64;
let mut t_1107: Arc<str> = Arc::<str>::from("");
let mut t_1108: Arc<str> = Arc::<str>::from("");
let mut t_1109: Big = Big::default();
let mut t_1110: Big = Big::default();
let mut t_1111: Big = Big::default();
let mut t_1112: u64 = 0u64;
let mut t_1113: Arc<str> = Arc::<str>::from("");
let mut t_1114: Big = Big::default();
let mut t_1115: Big = Big::default();
let mut t_1116: Big = Big::default();
let mut t_1117: u64 = 0u64;
let mut t_1118: Arc<str> = Arc::<str>::from("");
let mut t_1119: Arc<str> = Arc::<str>::from("");
let mut t_1120: Arc<str> = Arc::<str>::from("");
let mut t_1121: Big = Big::default();
let mut t_1122: Big = Big::default();
let mut t_1123: Big = Big::default();
let mut t_1124: u64 = 0u64;
let mut t_1125: Arc<str> = Arc::<str>::from("");
let mut t_1126: Arc<str> = Arc::<str>::from("");
let mut t_1127: Arc<str> = Arc::<str>::from("");
let mut t_1128: Big = Big::default();
let mut t_1129: Big = Big::default();
let mut t_1130: Big = Big::default();
let mut t_1131: u64 = 0u64;
let mut t_1132: Arc<str> = Arc::<str>::from("");
let mut t_1133: Big = Big::default();
let mut t_1134: Big = Big::default();
let mut t_1135: Big = Big::default();
let mut t_1136: u64 = 0u64;
let mut t_1137: Arc<str> = Arc::<str>::from("");
let mut t_1138: Big = Big::default();
let mut t_1139: Big = Big::default();
let mut t_1140: Big = Big::default();
let mut t_1141: u64 = 0u64;
let mut t_1142: Arc<str> = Arc::<str>::from("");
let mut t_1143: Big = Big::default();
let mut t_1144: Big = Big::default();
let mut t_1145: Big = Big::default();
let mut t_1146: u64 = 0u64;
let mut t_1147: Arc<str> = Arc::<str>::from("");
let mut t_1148: Arc<str> = Arc::<str>::from("");
let mut t_1149: Big = Big::default();
let mut t_1150: Big = Big::default();
let mut t_1151: Big = Big::default();
let mut t_1152: u64 = 0u64;
let mut t_1153: Arc<str> = Arc::<str>::from("");
let mut t_1154: Big = Big::default();
let mut t_1155: Big = Big::default();
let mut t_1156: Big = Big::default();
let mut t_1157: u64 = 0u64;
let mut t_1158: Arc<str> = Arc::<str>::from("");
let mut t_1159: Arc<str> = Arc::<str>::from("");
let mut t_1160: Big = Big::default();
let mut t_1161: Big = Big::default();
let mut t_1162: Big = Big::default();
let mut t_1163: u64 = 0u64;
let mut t_1164: Arc<str> = Arc::<str>::from("");
let mut t_1165: Big = Big::default();
let mut t_1166: Big = Big::default();
let mut t_1167: Big = Big::default();
let mut t_1168: u64 = 0u64;
let mut t_1169: Arc<str> = Arc::<str>::from("");
let mut t_1170: Arc<str> = Arc::<str>::from("");
let mut t_1171: Big = Big::default();
let mut t_1172: Big = Big::default();
let mut t_1173: Big = Big::default();
let mut t_1174: u64 = 0u64;
let mut t_1175: Arc<str> = Arc::<str>::from("");
let mut t_1176: Big = Big::default();
let mut t_1177: Big = Big::default();
let mut t_1178: Big = Big::default();
let mut t_1179: u64 = 0u64;
let mut t_1180: Arc<str> = Arc::<str>::from("");
let mut t_1181: Arc<str> = Arc::<str>::from("");
let mut t_1182: Arc<str> = Arc::<str>::from("");
let mut t_1183: Big = Big::default();
let mut t_1184: Big = Big::default();
let mut t_1185: Big = Big::default();
let mut t_1186: u64 = 0u64;
let mut t_1187: Arc<str> = Arc::<str>::from("");
let mut t_1188: Arc<str> = Arc::<str>::from("");
let mut t_1189: Arc<str> = Arc::<str>::from("");
let mut t_1190: Big = Big::default();
let mut t_1191: Big = Big::default();
let mut t_1192: Big = Big::default();
let mut t_1193: u64 = 0u64;
let mut t_1194: Arc<str> = Arc::<str>::from("");
let mut t_1195: Big = Big::default();
let mut t_1196: Big = Big::default();
let mut t_1197: Big = Big::default();
let mut t_1198: u64 = 0u64;
let mut t_1199: Arc<str> = Arc::<str>::from("");
let mut t_1200: Big = Big::default();
let mut t_1201: Big = Big::default();
let mut t_1202: Big = Big::default();
let mut t_1203: u64 = 0u64;
let mut t_1204: Arc<str> = Arc::<str>::from("");
let mut t_1205: Big = Big::default();
let mut t_1206: Big = Big::default();
let mut t_1207: Big = Big::default();
let mut t_1208: u64 = 0u64;
let mut t_1209: Arc<str> = Arc::<str>::from("");
let mut t_1210: Arc<str> = Arc::<str>::from("");
let mut t_1211: Big = Big::default();
let mut t_1212: Big = Big::default();
let mut t_1213: Big = Big::default();
let mut t_1214: u64 = 0u64;
let mut t_1215: Arc<str> = Arc::<str>::from("");
let mut t_1216: Big = Big::default();
let mut t_1217: Big = Big::default();
let mut t_1218: Big = Big::default();
let mut t_1219: u64 = 0u64;
let mut t_1220: Arc<str> = Arc::<str>::from("");
let mut t_1221: Arc<str> = Arc::<str>::from("");
let mut t_1222: Big = Big::default();
let mut t_1223: Big = Big::default();
let mut t_1224: Big = Big::default();
let mut t_1225: u64 = 0u64;
let mut t_1226: Arc<str> = Arc::<str>::from("");
let mut t_1227: Big = Big::default();
let mut t_1228: Big = Big::default();
let mut t_1229: Big = Big::default();
let mut t_1230: u64 = 0u64;
let mut t_1231: Arc<str> = Arc::<str>::from("");
let mut t_1232: Arc<str> = Arc::<str>::from("");
let mut t_1233: Big = Big::default();
let mut t_1234: Big = Big::default();
let mut t_1235: Big = Big::default();
let mut t_1236: u64 = 0u64;
let mut t_1237: Arc<str> = Arc::<str>::from("");
let mut t_1238: Big = Big::default();
let mut t_1239: Big = Big::default();
let mut t_1240: Big = Big::default();
let mut t_1241: u64 = 0u64;
let mut t_1242: Arc<str> = Arc::<str>::from("");
let mut t_1243: Arc<str> = Arc::<str>::from("");
let mut t_1244: Arc<str> = Arc::<str>::from("");
let mut t_1245: Big = Big::default();
let mut t_1246: Big = Big::default();
let mut t_1247: Big = Big::default();
let mut t_1248: u64 = 0u64;
let mut t_1249: Arc<str> = Arc::<str>::from("");
let mut t_1250: Arc<str> = Arc::<str>::from("");
let mut r_1251: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1252: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1253: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1254: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1255: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1256: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1257: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_1258: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1259: Arc<str> = Arc::<str>::from("");
let mut t_1260: Arc<str> = Arc::<str>::from("");
let mut v_1261: Arc<str> = Arc::<str>::from("");
let mut t_1262: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1263: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_1264: Tstrata_types_Result_d3421c51 = Tstrata_types_Result_d3421c51::__nm_zero();
let mut v_1265: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_1266: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut v_1267: Arc<str> = Arc::<str>::from("");
let mut r_1268: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut v_1269: Arc<str> = Arc::<str>::from("");
let mut r_1270: Tstrata_types_Result_78445723 = Tstrata_types_Result_78445723::__nm_zero();
let mut v_1271: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_1272: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_1273: Tstd_Set_0b61d4a8 = Tstd_Set_0b61d4a8::__nm_zero();
let mut t_1274: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_1275: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut v_1276: Arc<str> = Arc::<str>::from("");
let mut r_1277: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut r_1278: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut r_1279: Tstrata_types_Result_31c6ac90 = Tstrata_types_Result_31c6ac90::__nm_zero();
let mut v_1280: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut t_1281: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut v_1282: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1283: Big = Big::default();
let mut t_1284: Big = Big::default();
let mut t_1285: u8 = 0u8;
let mut t_1286: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1287: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut t_1288: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut t_1289: Arc<str> = Arc::<str>::from("");
let mut t_1290: u64 = 0u64;
let mut t_1291: u64 = 0u64;
let mut v_1293: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1294: Tstrata_types_Result_46ef12a2 = Tstrata_types_Result_46ef12a2::__nm_zero();
let mut v_1295: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_1296: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1297: Arc<str> = Arc::<str>::from("");
let mut r_1298: Tstrata_types_Result_142d2a70 = Tstrata_types_Result_142d2a70::__nm_zero();
let mut v_1299: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1300: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut v_1301: Arc<str> = Arc::<str>::from("");
let mut r_1302: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut v_1303: Arc<str> = Arc::<str>::from("");
let mut r_1304: Tstrata_types_Result_eb948ebf = Tstrata_types_Result_eb948ebf::__nm_zero();
let mut v_1305: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1306: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_1307: Tstd_Set_518d1d98 = Tstd_Set_518d1d98::__nm_zero();
let mut t_1308: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_1309: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut v_1310: Arc<str> = Arc::<str>::from("");
let mut r_1311: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut r_1312: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut r_1313: Tstrata_types_Result_35f0b83f = Tstrata_types_Result_35f0b83f::__nm_zero();
let mut v_1314: Tstd_Option_e11fcfff = Tstd_Option_e11fcfff::__nm_zero();
let mut t_1315: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_1316: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1317: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1318: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut t_1319: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut t_1320: Arc<str> = Arc::<str>::from("");
let mut t_1321: u64 = 0u64;
let mut t_1322: u64 = 0u64;
let mut v_1324: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1325: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_1326: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1327: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1328: Arc<str> = Arc::<str>::from("");
let mut r_1329: Tstrata_types_Result_b458f903 = Tstrata_types_Result_b458f903::__nm_zero();
let mut v_1330: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1331: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_1332: Arc<str> = Arc::<str>::from("");
let mut r_1333: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut v_1334: Arc<str> = Arc::<str>::from("");
let mut r_1335: Tstrata_types_Result_1842ade8 = Tstrata_types_Result_1842ade8::__nm_zero();
let mut v_1336: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1337: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1338: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_1339: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_1340: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_1341: Arc<str> = Arc::<str>::from("");
let mut r_1342: Tstrata_types_Result_b7cb754b = Tstrata_types_Result_b7cb754b::__nm_zero();
let mut r_1343: Tstrata_types_Result_b7cb754b = Tstrata_types_Result_b7cb754b::__nm_zero();
let mut v_1344: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut t_1345: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut v_1346: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1347: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1348: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut t_1349: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut t_1350: Arc<str> = Arc::<str>::from("");
let mut t_1351: u64 = 0u64;
let mut t_1352: u64 = 0u64;
let mut v_1354: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1355: Tstrata_types_Result_e73f096c = Tstrata_types_Result_e73f096c::__nm_zero();
let mut v_1356: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_1357: u8 = 0u8;
let mut t_1358: Arc<str> = Arc::<str>::from("");
let mut t_1359: Arc<str> = Arc::<str>::from("");
let mut t_1360: Arc<str> = Arc::<str>::from("");
let mut t_1363: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_1364: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1365: u8 = 0u8;
let mut t_1366: Arc<str> = Arc::<str>::from("");
let mut t_1367: Arc<str> = Arc::<str>::from("");
let mut t_1368: Arc<str> = Arc::<str>::from("");
let mut t_1369: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1370: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1371: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1372: Arc<str> = Arc::<str>::from("");
let mut t_1373: u64 = 0u64;
let mut t_1374: u64 = 0u64;
let mut v_1376: Arc<str> = Arc::<str>::from("");
let mut t_1377: Arc<str> = Arc::<str>::from("");
let mut t_1378: Arc<str> = Arc::<str>::from("");
let mut r_1379: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1380: Arc<str> = Arc::<str>::from("");
let mut r_1381: Arc<str> = Arc::<str>::from("");
let mut t_1382: Arc<str> = Arc::<str>::from("");
let mut r_1383: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut r_1384: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut v_1385: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_1386: Arc<str> = Arc::<str>::from("");
let mut t_1387: Arc<str> = Arc::<str>::from("");
let mut t_1388: Arc<str> = Arc::<str>::from("");
let mut t_1389: Arc<str> = Arc::<str>::from("");
let mut r_1390: Tstrata_types_Result_e510a056 = Tstrata_types_Result_e510a056::__nm_zero();
let mut v_1391: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_1392: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut v_1393: Arc<str> = Arc::<str>::from("");
let mut r_1394: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut v_1395: Arc<str> = Arc::<str>::from("");
let mut r_1396: Tstrata_types_Result_35d47933 = Tstrata_types_Result_35d47933::__nm_zero();
let mut v_1397: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1398: Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_EventKind| -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>);
let mut t_1399: Tstd_Set_e3297a79 = Tstd_Set_e3297a79::__nm_zero();
let mut t_1400: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut t_1401: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut v_1402: Arc<str> = Arc::<str>::from("");
let mut r_1403: Tstrata_types_Result_c0ed982e = Tstrata_types_Result_c0ed982e::__nm_zero();
let mut r_1404: Tstrata_types_Result_c0ed982e = Tstrata_types_Result_c0ed982e::__nm_zero();
let mut v_1405: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut t_1406: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut v_1407: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1408: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1409: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_1410: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_1411: Arc<str> = Arc::<str>::from("");
let mut t_1412: u64 = 0u64;
let mut t_1413: u64 = 0u64;
let mut v_1415: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1416: Big = Big::default();
let mut t_1417: Big = Big::default();
let mut t_1418: u8 = 0u8;
let mut t_1419: Big = Big::default();
let mut t_1420: Big = Big::default();
let mut t_1421: u8 = 0u8;
let mut t_1422: u8 = 0u8;
let mut r_1423: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1424: Arc<str> = Arc::<str>::from("");
let mut t_1425: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_1426: Arc<str> = Arc::<str>::from("");
let mut r_1427: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_1428: Arc<str> = Arc::<str>::from("");
let mut r_1429: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_1430: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1431: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1432: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1433: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1434: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut v_1435: Arc<str> = Arc::<str>::from("");
let mut r_1436: Tstrata_types_Result_ec18d034 = Tstrata_types_Result_ec18d034::__nm_zero();
let mut r_1437: Tstrata_types_Result_ec18d034 = Tstrata_types_Result_ec18d034::__nm_zero();
let mut v_1438: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_1439: Tstrata_types_Selector = Tstrata_types_Selector::__nm_zero();
let mut v_1440: Arc<str> = Arc::<str>::from("");
let mut r_1441: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1442: Arc<str> = Arc::<str>::from("");
let mut r_1443: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1444: Arc<str> = Arc::<str>::from("");
let mut r_1445: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1446: Arc<str> = Arc::<str>::from("");
let mut r_1447: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
let mut v_1448: Arc<str> = Arc::<str>::from("");
let mut r_1449: Tstrata_types_Result_d86f8395 = Tstrata_types_Result_d86f8395::__nm_zero();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_0 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C0) };
r_1279 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_0)) };
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1 = __f0.clone();
t_2 = __nm_bofu((((v_1.len() as u64)) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
if (t_4) != 0 {
r_1278 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(Arc::<str>::from("segments names no segment"))) };
} else {
t_5 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_6 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_5)) };
t_7 = t_6;
t_9 = 0u64;
t_10 = (v_1.len() as u64);
'l_L_11: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = v_1[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
v_12 = __f0.clone();
t_13 = k_std_str_is_ascii_64b7761e(t_8.clone());
if (t_13) != 0 {
t_14 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
t_15 = Big::S(32i64);
t_16 = __nm_beq(t_14, t_15);
if (t_16) != 0 {
t_40 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_17(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_41 = k_std_str_bytes_33c0a508(t_8.clone());
t_42 = k_std_array_all_2c953a97_u(t_40, t_41);
if (t_42) != 0 {
t_43 = k_std_str_lower_ascii_e68674d5(t_8.clone());
t_44 = Big::S(0i64);
t_45 = Big::S(8i64);
t_46 = __nm_bofu(((__nm_sblen(&*(t_43.clone()))) as u128));
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (((__nm_blt(t_45.clone(), Big::S(0i64))) | (((__nm_blt(t_46.clone(), t_44.clone())) | (__nm_blt(__nm_bsub(t_46.clone(), t_44.clone()), t_45.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_47 = (((__nm_btos(t_44.clone())) as u64)).wrapping_add(((__nm_btos(t_45.clone())) as u64));
if ((((((__nm_sbound(&*(t_43.clone()), ((__nm_btos(t_44.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_43.clone()), t_47)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_48 = __nm_sslice(&*(t_43), ((__nm_btos(t_44)) as u64), ((__nm_btos(t_45)) as u64));
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from("-")));
t_50 = k_std_str_lower_ascii_e68674d5(t_8.clone());
t_51 = Big::S(8i64);
t_52 = Big::S(4i64);
t_53 = __nm_bofu(((__nm_sblen(&*(t_50.clone()))) as u128));
if (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(t_53.clone(), t_51.clone())) | (__nm_blt(__nm_bsub(t_53.clone(), t_51.clone()), t_52.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_54 = (((__nm_btos(t_51.clone())) as u64)).wrapping_add(((__nm_btos(t_52.clone())) as u64));
if ((((((__nm_sbound(&*(t_50.clone()), ((__nm_btos(t_51.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_50.clone()), t_54)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_55 = __nm_sslice(&*(t_50), ((__nm_btos(t_51)) as u64), ((__nm_btos(t_52)) as u64));
t_56 = __nm_cat(&*(t_49), &*(t_55));
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from("-")));
t_58 = k_std_str_lower_ascii_e68674d5(t_8.clone());
t_59 = Big::S(12i64);
t_60 = Big::S(4i64);
t_61 = __nm_bofu(((__nm_sblen(&*(t_58.clone()))) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_61.clone(), t_59.clone())) | (__nm_blt(__nm_bsub(t_61.clone(), t_59.clone()), t_60.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_62 = (((__nm_btos(t_59.clone())) as u64)).wrapping_add(((__nm_btos(t_60.clone())) as u64));
if ((((((__nm_sbound(&*(t_58.clone()), ((__nm_btos(t_59.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_58.clone()), t_62)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_63 = __nm_sslice(&*(t_58), ((__nm_btos(t_59)) as u64), ((__nm_btos(t_60)) as u64));
t_64 = __nm_cat(&*(t_57), &*(t_63));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from("-")));
t_66 = k_std_str_lower_ascii_e68674d5(t_8.clone());
t_67 = Big::S(16i64);
t_68 = Big::S(4i64);
t_69 = __nm_bofu(((__nm_sblen(&*(t_66.clone()))) as u128));
if (((__nm_blt(t_67.clone(), Big::S(0i64))) | (((__nm_blt(t_68.clone(), Big::S(0i64))) | (((__nm_blt(t_69.clone(), t_67.clone())) | (__nm_blt(__nm_bsub(t_69.clone(), t_67.clone()), t_68.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_70 = (((__nm_btos(t_67.clone())) as u64)).wrapping_add(((__nm_btos(t_68.clone())) as u64));
if ((((((__nm_sbound(&*(t_66.clone()), ((__nm_btos(t_67.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_66.clone()), t_70)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_71 = __nm_sslice(&*(t_66), ((__nm_btos(t_67)) as u64), ((__nm_btos(t_68)) as u64));
t_72 = __nm_cat(&*(t_65), &*(t_71));
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from("-")));
t_74 = k_std_str_lower_ascii_e68674d5(t_8.clone());
t_75 = Big::S(20i64);
t_76 = Big::S(12i64);
t_77 = __nm_bofu(((__nm_sblen(&*(t_74.clone()))) as u128));
if (((__nm_blt(t_75.clone(), Big::S(0i64))) | (((__nm_blt(t_76.clone(), Big::S(0i64))) | (((__nm_blt(t_77.clone(), t_75.clone())) | (__nm_blt(__nm_bsub(t_77.clone(), t_75.clone()), t_76.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_78 = (((__nm_btos(t_75.clone())) as u64)).wrapping_add(((__nm_btos(t_76.clone())) as u64));
if ((((((__nm_sbound(&*(t_74.clone()), ((__nm_btos(t_75.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_74.clone()), t_78)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_79 = __nm_sslice(&*(t_74), ((__nm_btos(t_75)) as u64), ((__nm_btos(t_76)) as u64));
t_80 = __nm_cat(&*(t_73), &*(t_79));
r_81 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_80)) };
} else {
r_81 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1257 = r_81;
} else {
t_82 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
t_83 = Big::S(36i64);
t_84 = __nm_beq(t_82, t_83);
if (t_84) != 0 {
t_85 = Big::S(8i64);
t_86 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (__nm_ble(t_86, t_85.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_87 = __nm_sbat(&*(t_8.clone()), ((__nm_btos(t_85)) as u64));
t_88 = __nm_bofu(((t_87) as u128));
t_89 = Big::S(45i64);
t_90 = __nm_beq(t_88, t_89);
t_91 = Big::S(13i64);
t_92 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_91.clone(), Big::S(0i64))) | (__nm_ble(t_92, t_91.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_93 = __nm_sbat(&*(t_8.clone()), ((__nm_btos(t_91)) as u64));
t_94 = __nm_bofu(((t_93) as u128));
t_95 = Big::S(45i64);
t_96 = __nm_beq(t_94, t_95);
t_97 = ((t_90) & (t_96));
t_98 = Big::S(18i64);
t_99 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_98.clone(), Big::S(0i64))) | (__nm_ble(t_99, t_98.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_100 = __nm_sbat(&*(t_8.clone()), ((__nm_btos(t_98)) as u64));
t_101 = __nm_bofu(((t_100) as u128));
t_102 = Big::S(45i64);
t_103 = __nm_beq(t_101, t_102);
t_104 = ((t_97) & (t_103));
t_105 = Big::S(23i64);
t_106 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_105.clone(), Big::S(0i64))) | (__nm_ble(t_106, t_105.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_107 = __nm_sbat(&*(t_8.clone()), ((__nm_btos(t_105)) as u64));
t_108 = __nm_bofu(((t_107) as u128));
t_109 = Big::S(45i64);
t_110 = __nm_beq(t_108, t_109);
t_111 = ((t_104) & (t_110));
if (t_111) != 0 {
t_135 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_112(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_136 = Big::S(0i64);
t_137 = Big::S(8i64);
t_138 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_136.clone(), Big::S(0i64))) | (((__nm_blt(t_137.clone(), Big::S(0i64))) | (((__nm_blt(t_138.clone(), t_136.clone())) | (__nm_blt(__nm_bsub(t_138.clone(), t_136.clone()), t_137.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_139 = (((__nm_btos(t_136.clone())) as u64)).wrapping_add(((__nm_btos(t_137.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_136.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_139)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_140 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_136)) as u64), ((__nm_btos(t_137)) as u64));
t_141 = Big::S(9i64);
t_142 = Big::S(4i64);
t_143 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_141.clone(), Big::S(0i64))) | (((__nm_blt(t_142.clone(), Big::S(0i64))) | (((__nm_blt(t_143.clone(), t_141.clone())) | (__nm_blt(__nm_bsub(t_143.clone(), t_141.clone()), t_142.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_144 = (((__nm_btos(t_141.clone())) as u64)).wrapping_add(((__nm_btos(t_142.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_141.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_144)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_145 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_141)) as u64), ((__nm_btos(t_142)) as u64));
t_146 = __nm_cat(&*(t_140), &*(t_145));
t_147 = Big::S(14i64);
t_148 = Big::S(4i64);
t_149 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_147.clone(), Big::S(0i64))) | (((__nm_blt(t_148.clone(), Big::S(0i64))) | (((__nm_blt(t_149.clone(), t_147.clone())) | (__nm_blt(__nm_bsub(t_149.clone(), t_147.clone()), t_148.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_150 = (((__nm_btos(t_147.clone())) as u64)).wrapping_add(((__nm_btos(t_148.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_147.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_150)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_151 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_147)) as u64), ((__nm_btos(t_148)) as u64));
t_152 = __nm_cat(&*(t_146), &*(t_151));
t_153 = Big::S(19i64);
t_154 = Big::S(4i64);
t_155 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_153.clone(), Big::S(0i64))) | (((__nm_blt(t_154.clone(), Big::S(0i64))) | (((__nm_blt(t_155.clone(), t_153.clone())) | (__nm_blt(__nm_bsub(t_155.clone(), t_153.clone()), t_154.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_156 = (((__nm_btos(t_153.clone())) as u64)).wrapping_add(((__nm_btos(t_154.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_153.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_156)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_157 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_153)) as u64), ((__nm_btos(t_154)) as u64));
t_158 = __nm_cat(&*(t_152), &*(t_157));
t_159 = Big::S(24i64);
t_160 = Big::S(12i64);
t_161 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_159.clone(), Big::S(0i64))) | (((__nm_blt(t_160.clone(), Big::S(0i64))) | (((__nm_blt(t_161.clone(), t_159.clone())) | (__nm_blt(__nm_bsub(t_161.clone(), t_159.clone()), t_160.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_162 = (((__nm_btos(t_159.clone())) as u64)).wrapping_add(((__nm_btos(t_160.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_159.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_162)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_163 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_159)) as u64), ((__nm_btos(t_160)) as u64));
t_164 = __nm_cat(&*(t_158), &*(t_163));
t_165 = k_std_str_bytes_33c0a508(t_164);
t_166 = k_std_array_all_2c953a97_u(t_135, t_165);
if (t_166) != 0 {
t_167 = Big::S(0i64);
t_168 = Big::S(8i64);
t_169 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_167.clone(), Big::S(0i64))) | (((__nm_blt(t_168.clone(), Big::S(0i64))) | (((__nm_blt(t_169.clone(), t_167.clone())) | (__nm_blt(__nm_bsub(t_169.clone(), t_167.clone()), t_168.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_170 = (((__nm_btos(t_167.clone())) as u64)).wrapping_add(((__nm_btos(t_168.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_167.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_170)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_171 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_167)) as u64), ((__nm_btos(t_168)) as u64));
t_172 = Big::S(9i64);
t_173 = Big::S(4i64);
t_174 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_172.clone(), Big::S(0i64))) | (((__nm_blt(t_173.clone(), Big::S(0i64))) | (((__nm_blt(t_174.clone(), t_172.clone())) | (__nm_blt(__nm_bsub(t_174.clone(), t_172.clone()), t_173.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_175 = (((__nm_btos(t_172.clone())) as u64)).wrapping_add(((__nm_btos(t_173.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_172.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_175)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_176 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_172)) as u64), ((__nm_btos(t_173)) as u64));
t_177 = __nm_cat(&*(t_171), &*(t_176));
t_178 = Big::S(14i64);
t_179 = Big::S(4i64);
t_180 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_178.clone(), Big::S(0i64))) | (((__nm_blt(t_179.clone(), Big::S(0i64))) | (((__nm_blt(t_180.clone(), t_178.clone())) | (__nm_blt(__nm_bsub(t_180.clone(), t_178.clone()), t_179.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_181 = (((__nm_btos(t_178.clone())) as u64)).wrapping_add(((__nm_btos(t_179.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_178.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_181)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_182 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_178)) as u64), ((__nm_btos(t_179)) as u64));
t_183 = __nm_cat(&*(t_177), &*(t_182));
t_184 = Big::S(19i64);
t_185 = Big::S(4i64);
t_186 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_184.clone(), Big::S(0i64))) | (((__nm_blt(t_185.clone(), Big::S(0i64))) | (((__nm_blt(t_186.clone(), t_184.clone())) | (__nm_blt(__nm_bsub(t_186.clone(), t_184.clone()), t_185.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_187 = (((__nm_btos(t_184.clone())) as u64)).wrapping_add(((__nm_btos(t_185.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_184.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_187)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_188 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_184)) as u64), ((__nm_btos(t_185)) as u64));
t_189 = __nm_cat(&*(t_183), &*(t_188));
t_190 = Big::S(24i64);
t_191 = Big::S(12i64);
t_192 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_190.clone(), Big::S(0i64))) | (((__nm_blt(t_191.clone(), Big::S(0i64))) | (((__nm_blt(t_192.clone(), t_190.clone())) | (__nm_blt(__nm_bsub(t_192.clone(), t_190.clone()), t_191.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_193 = (((__nm_btos(t_190.clone())) as u64)).wrapping_add(((__nm_btos(t_191.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_190.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_193)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_194 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_190)) as u64), ((__nm_btos(t_191)) as u64));
t_195 = __nm_cat(&*(t_189), &*(t_194));
t_196 = k_std_str_lower_ascii_e68674d5(t_195);
t_197 = Big::S(0i64);
t_198 = Big::S(8i64);
t_199 = __nm_bofu(((__nm_sblen(&*(t_196.clone()))) as u128));
if (((__nm_blt(t_197.clone(), Big::S(0i64))) | (((__nm_blt(t_198.clone(), Big::S(0i64))) | (((__nm_blt(t_199.clone(), t_197.clone())) | (__nm_blt(__nm_bsub(t_199.clone(), t_197.clone()), t_198.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_200 = (((__nm_btos(t_197.clone())) as u64)).wrapping_add(((__nm_btos(t_198.clone())) as u64));
if ((((((__nm_sbound(&*(t_196.clone()), ((__nm_btos(t_197.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_196.clone()), t_200)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_201 = __nm_sslice(&*(t_196), ((__nm_btos(t_197)) as u64), ((__nm_btos(t_198)) as u64));
t_202 = __nm_cat(&*(t_201), &*(Arc::<str>::from("-")));
t_203 = Big::S(0i64);
t_204 = Big::S(8i64);
t_205 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_203.clone(), Big::S(0i64))) | (((__nm_blt(t_204.clone(), Big::S(0i64))) | (((__nm_blt(t_205.clone(), t_203.clone())) | (__nm_blt(__nm_bsub(t_205.clone(), t_203.clone()), t_204.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_206 = (((__nm_btos(t_203.clone())) as u64)).wrapping_add(((__nm_btos(t_204.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_203.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_206)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_207 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_203)) as u64), ((__nm_btos(t_204)) as u64));
t_208 = Big::S(9i64);
t_209 = Big::S(4i64);
t_210 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_208.clone(), Big::S(0i64))) | (((__nm_blt(t_209.clone(), Big::S(0i64))) | (((__nm_blt(t_210.clone(), t_208.clone())) | (__nm_blt(__nm_bsub(t_210.clone(), t_208.clone()), t_209.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_211 = (((__nm_btos(t_208.clone())) as u64)).wrapping_add(((__nm_btos(t_209.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_208.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_211)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_212 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_208)) as u64), ((__nm_btos(t_209)) as u64));
t_213 = __nm_cat(&*(t_207), &*(t_212));
t_214 = Big::S(14i64);
t_215 = Big::S(4i64);
t_216 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_214.clone(), Big::S(0i64))) | (((__nm_blt(t_215.clone(), Big::S(0i64))) | (((__nm_blt(t_216.clone(), t_214.clone())) | (__nm_blt(__nm_bsub(t_216.clone(), t_214.clone()), t_215.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_217 = (((__nm_btos(t_214.clone())) as u64)).wrapping_add(((__nm_btos(t_215.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_214.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_217)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_218 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_214)) as u64), ((__nm_btos(t_215)) as u64));
t_219 = __nm_cat(&*(t_213), &*(t_218));
t_220 = Big::S(19i64);
t_221 = Big::S(4i64);
t_222 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_220.clone(), Big::S(0i64))) | (((__nm_blt(t_221.clone(), Big::S(0i64))) | (((__nm_blt(t_222.clone(), t_220.clone())) | (__nm_blt(__nm_bsub(t_222.clone(), t_220.clone()), t_221.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_223 = (((__nm_btos(t_220.clone())) as u64)).wrapping_add(((__nm_btos(t_221.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_220.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_223)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_224 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_220)) as u64), ((__nm_btos(t_221)) as u64));
t_225 = __nm_cat(&*(t_219), &*(t_224));
t_226 = Big::S(24i64);
t_227 = Big::S(12i64);
t_228 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_226.clone(), Big::S(0i64))) | (((__nm_blt(t_227.clone(), Big::S(0i64))) | (((__nm_blt(t_228.clone(), t_226.clone())) | (__nm_blt(__nm_bsub(t_228.clone(), t_226.clone()), t_227.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_229 = (((__nm_btos(t_226.clone())) as u64)).wrapping_add(((__nm_btos(t_227.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_226.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_229)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_230 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_226)) as u64), ((__nm_btos(t_227)) as u64));
t_231 = __nm_cat(&*(t_225), &*(t_230));
t_232 = k_std_str_lower_ascii_e68674d5(t_231);
t_233 = Big::S(8i64);
t_234 = Big::S(4i64);
t_235 = __nm_bofu(((__nm_sblen(&*(t_232.clone()))) as u128));
if (((__nm_blt(t_233.clone(), Big::S(0i64))) | (((__nm_blt(t_234.clone(), Big::S(0i64))) | (((__nm_blt(t_235.clone(), t_233.clone())) | (__nm_blt(__nm_bsub(t_235.clone(), t_233.clone()), t_234.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_236 = (((__nm_btos(t_233.clone())) as u64)).wrapping_add(((__nm_btos(t_234.clone())) as u64));
if ((((((__nm_sbound(&*(t_232.clone()), ((__nm_btos(t_233.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_232.clone()), t_236)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_237 = __nm_sslice(&*(t_232), ((__nm_btos(t_233)) as u64), ((__nm_btos(t_234)) as u64));
t_238 = __nm_cat(&*(t_202), &*(t_237));
t_239 = __nm_cat(&*(t_238), &*(Arc::<str>::from("-")));
t_240 = Big::S(0i64);
t_241 = Big::S(8i64);
t_242 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_240.clone(), Big::S(0i64))) | (((__nm_blt(t_241.clone(), Big::S(0i64))) | (((__nm_blt(t_242.clone(), t_240.clone())) | (__nm_blt(__nm_bsub(t_242.clone(), t_240.clone()), t_241.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_243 = (((__nm_btos(t_240.clone())) as u64)).wrapping_add(((__nm_btos(t_241.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_240.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_243)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_244 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_240)) as u64), ((__nm_btos(t_241)) as u64));
t_245 = Big::S(9i64);
t_246 = Big::S(4i64);
t_247 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_245.clone(), Big::S(0i64))) | (((__nm_blt(t_246.clone(), Big::S(0i64))) | (((__nm_blt(t_247.clone(), t_245.clone())) | (__nm_blt(__nm_bsub(t_247.clone(), t_245.clone()), t_246.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_248 = (((__nm_btos(t_245.clone())) as u64)).wrapping_add(((__nm_btos(t_246.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_245.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_248)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_249 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_245)) as u64), ((__nm_btos(t_246)) as u64));
t_250 = __nm_cat(&*(t_244), &*(t_249));
t_251 = Big::S(14i64);
t_252 = Big::S(4i64);
t_253 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_251.clone(), Big::S(0i64))) | (((__nm_blt(t_252.clone(), Big::S(0i64))) | (((__nm_blt(t_253.clone(), t_251.clone())) | (__nm_blt(__nm_bsub(t_253.clone(), t_251.clone()), t_252.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_254 = (((__nm_btos(t_251.clone())) as u64)).wrapping_add(((__nm_btos(t_252.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_251.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_254)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_255 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_251)) as u64), ((__nm_btos(t_252)) as u64));
t_256 = __nm_cat(&*(t_250), &*(t_255));
t_257 = Big::S(19i64);
t_258 = Big::S(4i64);
t_259 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_257.clone(), Big::S(0i64))) | (((__nm_blt(t_258.clone(), Big::S(0i64))) | (((__nm_blt(t_259.clone(), t_257.clone())) | (__nm_blt(__nm_bsub(t_259.clone(), t_257.clone()), t_258.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_260 = (((__nm_btos(t_257.clone())) as u64)).wrapping_add(((__nm_btos(t_258.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_257.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_260)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_261 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_257)) as u64), ((__nm_btos(t_258)) as u64));
t_262 = __nm_cat(&*(t_256), &*(t_261));
t_263 = Big::S(24i64);
t_264 = Big::S(12i64);
t_265 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_263.clone(), Big::S(0i64))) | (((__nm_blt(t_264.clone(), Big::S(0i64))) | (((__nm_blt(t_265.clone(), t_263.clone())) | (__nm_blt(__nm_bsub(t_265.clone(), t_263.clone()), t_264.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_266 = (((__nm_btos(t_263.clone())) as u64)).wrapping_add(((__nm_btos(t_264.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_263.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_266)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_267 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_263)) as u64), ((__nm_btos(t_264)) as u64));
t_268 = __nm_cat(&*(t_262), &*(t_267));
t_269 = k_std_str_lower_ascii_e68674d5(t_268);
t_270 = Big::S(12i64);
t_271 = Big::S(4i64);
t_272 = __nm_bofu(((__nm_sblen(&*(t_269.clone()))) as u128));
if (((__nm_blt(t_270.clone(), Big::S(0i64))) | (((__nm_blt(t_271.clone(), Big::S(0i64))) | (((__nm_blt(t_272.clone(), t_270.clone())) | (__nm_blt(__nm_bsub(t_272.clone(), t_270.clone()), t_271.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_273 = (((__nm_btos(t_270.clone())) as u64)).wrapping_add(((__nm_btos(t_271.clone())) as u64));
if ((((((__nm_sbound(&*(t_269.clone()), ((__nm_btos(t_270.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_269.clone()), t_273)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_274 = __nm_sslice(&*(t_269), ((__nm_btos(t_270)) as u64), ((__nm_btos(t_271)) as u64));
t_275 = __nm_cat(&*(t_239), &*(t_274));
t_276 = __nm_cat(&*(t_275), &*(Arc::<str>::from("-")));
t_277 = Big::S(0i64);
t_278 = Big::S(8i64);
t_279 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_277.clone(), Big::S(0i64))) | (((__nm_blt(t_278.clone(), Big::S(0i64))) | (((__nm_blt(t_279.clone(), t_277.clone())) | (__nm_blt(__nm_bsub(t_279.clone(), t_277.clone()), t_278.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_280 = (((__nm_btos(t_277.clone())) as u64)).wrapping_add(((__nm_btos(t_278.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_277.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_280)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_281 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_277)) as u64), ((__nm_btos(t_278)) as u64));
t_282 = Big::S(9i64);
t_283 = Big::S(4i64);
t_284 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_282.clone(), Big::S(0i64))) | (((__nm_blt(t_283.clone(), Big::S(0i64))) | (((__nm_blt(t_284.clone(), t_282.clone())) | (__nm_blt(__nm_bsub(t_284.clone(), t_282.clone()), t_283.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_285 = (((__nm_btos(t_282.clone())) as u64)).wrapping_add(((__nm_btos(t_283.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_282.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_285)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_286 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_282)) as u64), ((__nm_btos(t_283)) as u64));
t_287 = __nm_cat(&*(t_281), &*(t_286));
t_288 = Big::S(14i64);
t_289 = Big::S(4i64);
t_290 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_288.clone(), Big::S(0i64))) | (((__nm_blt(t_289.clone(), Big::S(0i64))) | (((__nm_blt(t_290.clone(), t_288.clone())) | (__nm_blt(__nm_bsub(t_290.clone(), t_288.clone()), t_289.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_291 = (((__nm_btos(t_288.clone())) as u64)).wrapping_add(((__nm_btos(t_289.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_288.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_291)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_292 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_288)) as u64), ((__nm_btos(t_289)) as u64));
t_293 = __nm_cat(&*(t_287), &*(t_292));
t_294 = Big::S(19i64);
t_295 = Big::S(4i64);
t_296 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_294.clone(), Big::S(0i64))) | (((__nm_blt(t_295.clone(), Big::S(0i64))) | (((__nm_blt(t_296.clone(), t_294.clone())) | (__nm_blt(__nm_bsub(t_296.clone(), t_294.clone()), t_295.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_297 = (((__nm_btos(t_294.clone())) as u64)).wrapping_add(((__nm_btos(t_295.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_294.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_297)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_298 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_294)) as u64), ((__nm_btos(t_295)) as u64));
t_299 = __nm_cat(&*(t_293), &*(t_298));
t_300 = Big::S(24i64);
t_301 = Big::S(12i64);
t_302 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_300.clone(), Big::S(0i64))) | (((__nm_blt(t_301.clone(), Big::S(0i64))) | (((__nm_blt(t_302.clone(), t_300.clone())) | (__nm_blt(__nm_bsub(t_302.clone(), t_300.clone()), t_301.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_303 = (((__nm_btos(t_300.clone())) as u64)).wrapping_add(((__nm_btos(t_301.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_300.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_303)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_304 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_300)) as u64), ((__nm_btos(t_301)) as u64));
t_305 = __nm_cat(&*(t_299), &*(t_304));
t_306 = k_std_str_lower_ascii_e68674d5(t_305);
t_307 = Big::S(16i64);
t_308 = Big::S(4i64);
t_309 = __nm_bofu(((__nm_sblen(&*(t_306.clone()))) as u128));
if (((__nm_blt(t_307.clone(), Big::S(0i64))) | (((__nm_blt(t_308.clone(), Big::S(0i64))) | (((__nm_blt(t_309.clone(), t_307.clone())) | (__nm_blt(__nm_bsub(t_309.clone(), t_307.clone()), t_308.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_310 = (((__nm_btos(t_307.clone())) as u64)).wrapping_add(((__nm_btos(t_308.clone())) as u64));
if ((((((__nm_sbound(&*(t_306.clone()), ((__nm_btos(t_307.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_306.clone()), t_310)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_311 = __nm_sslice(&*(t_306), ((__nm_btos(t_307)) as u64), ((__nm_btos(t_308)) as u64));
t_312 = __nm_cat(&*(t_276), &*(t_311));
t_313 = __nm_cat(&*(t_312), &*(Arc::<str>::from("-")));
t_314 = Big::S(0i64);
t_315 = Big::S(8i64);
t_316 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_314.clone(), Big::S(0i64))) | (((__nm_blt(t_315.clone(), Big::S(0i64))) | (((__nm_blt(t_316.clone(), t_314.clone())) | (__nm_blt(__nm_bsub(t_316.clone(), t_314.clone()), t_315.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_317 = (((__nm_btos(t_314.clone())) as u64)).wrapping_add(((__nm_btos(t_315.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_314.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_317)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_318 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_314)) as u64), ((__nm_btos(t_315)) as u64));
t_319 = Big::S(9i64);
t_320 = Big::S(4i64);
t_321 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_319.clone(), Big::S(0i64))) | (((__nm_blt(t_320.clone(), Big::S(0i64))) | (((__nm_blt(t_321.clone(), t_319.clone())) | (__nm_blt(__nm_bsub(t_321.clone(), t_319.clone()), t_320.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_322 = (((__nm_btos(t_319.clone())) as u64)).wrapping_add(((__nm_btos(t_320.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_319.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_322)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_323 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_319)) as u64), ((__nm_btos(t_320)) as u64));
t_324 = __nm_cat(&*(t_318), &*(t_323));
t_325 = Big::S(14i64);
t_326 = Big::S(4i64);
t_327 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_325.clone(), Big::S(0i64))) | (((__nm_blt(t_326.clone(), Big::S(0i64))) | (((__nm_blt(t_327.clone(), t_325.clone())) | (__nm_blt(__nm_bsub(t_327.clone(), t_325.clone()), t_326.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_328 = (((__nm_btos(t_325.clone())) as u64)).wrapping_add(((__nm_btos(t_326.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_325.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_328)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_329 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_325)) as u64), ((__nm_btos(t_326)) as u64));
t_330 = __nm_cat(&*(t_324), &*(t_329));
t_331 = Big::S(19i64);
t_332 = Big::S(4i64);
t_333 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_331.clone(), Big::S(0i64))) | (((__nm_blt(t_332.clone(), Big::S(0i64))) | (((__nm_blt(t_333.clone(), t_331.clone())) | (__nm_blt(__nm_bsub(t_333.clone(), t_331.clone()), t_332.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_334 = (((__nm_btos(t_331.clone())) as u64)).wrapping_add(((__nm_btos(t_332.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_331.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_334)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_335 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_331)) as u64), ((__nm_btos(t_332)) as u64));
t_336 = __nm_cat(&*(t_330), &*(t_335));
t_337 = Big::S(24i64);
t_338 = Big::S(12i64);
t_339 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_337.clone(), Big::S(0i64))) | (((__nm_blt(t_338.clone(), Big::S(0i64))) | (((__nm_blt(t_339.clone(), t_337.clone())) | (__nm_blt(__nm_bsub(t_339.clone(), t_337.clone()), t_338.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_340 = (((__nm_btos(t_337.clone())) as u64)).wrapping_add(((__nm_btos(t_338.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_337.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_340)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_341 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_337)) as u64), ((__nm_btos(t_338)) as u64));
t_342 = __nm_cat(&*(t_336), &*(t_341));
t_343 = k_std_str_lower_ascii_e68674d5(t_342);
t_344 = Big::S(20i64);
t_345 = Big::S(12i64);
t_346 = __nm_bofu(((__nm_sblen(&*(t_343.clone()))) as u128));
if (((__nm_blt(t_344.clone(), Big::S(0i64))) | (((__nm_blt(t_345.clone(), Big::S(0i64))) | (((__nm_blt(t_346.clone(), t_344.clone())) | (__nm_blt(__nm_bsub(t_346.clone(), t_344.clone()), t_345.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_347 = (((__nm_btos(t_344.clone())) as u64)).wrapping_add(((__nm_btos(t_345.clone())) as u64));
if ((((((__nm_sbound(&*(t_343.clone()), ((__nm_btos(t_344.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_343.clone()), t_347)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_348 = __nm_sslice(&*(t_343), ((__nm_btos(t_344)) as u64), ((__nm_btos(t_345)) as u64));
t_349 = __nm_cat(&*(t_313), &*(t_348));
r_350 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_349)) };
} else {
r_350 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_351 = r_350;
} else {
r_351 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1256 = r_351;
} else {
t_352 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
t_353 = Big::S(38i64);
t_354 = __nm_beq(t_352, t_353);
if (t_354) != 0 {
t_355 = Big::S(0i64);
t_356 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_355.clone(), Big::S(0i64))) | (__nm_ble(t_356, t_355.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_357 = __nm_sbat(&*(t_8.clone()), ((__nm_btos(t_355)) as u64));
t_358 = __nm_bofu(((t_357) as u128));
t_359 = Big::S(123i64);
t_360 = __nm_beq(t_358, t_359);
t_361 = Big::S(37i64);
t_362 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_361.clone(), Big::S(0i64))) | (__nm_ble(t_362, t_361.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_363 = __nm_sbat(&*(t_8.clone()), ((__nm_btos(t_361)) as u64));
t_364 = __nm_bofu(((t_363) as u128));
t_365 = Big::S(125i64);
t_366 = __nm_beq(t_364, t_365);
t_367 = ((t_360) & (t_366));
if (t_367) != 0 {
t_368 = Big::S(1i64);
t_369 = Big::S(36i64);
t_370 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_368.clone(), Big::S(0i64))) | (((__nm_blt(t_369.clone(), Big::S(0i64))) | (((__nm_blt(t_370.clone(), t_368.clone())) | (__nm_blt(__nm_bsub(t_370.clone(), t_368.clone()), t_369.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_371 = (((__nm_btos(t_368.clone())) as u64)).wrapping_add(((__nm_btos(t_369.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_368.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_371)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_372 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_368)) as u64), ((__nm_btos(t_369)) as u64));
t_373 = Big::S(8i64);
t_374 = __nm_bofu(((__nm_sblen(&*(t_372.clone()))) as u128));
if (((__nm_blt(t_373.clone(), Big::S(0i64))) | (__nm_ble(t_374, t_373.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_375 = __nm_sbat(&*(t_372), ((__nm_btos(t_373)) as u64));
t_376 = __nm_bofu(((t_375) as u128));
t_377 = Big::S(45i64);
t_378 = __nm_beq(t_376, t_377);
t_379 = Big::S(1i64);
t_380 = Big::S(36i64);
t_381 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_379.clone(), Big::S(0i64))) | (((__nm_blt(t_380.clone(), Big::S(0i64))) | (((__nm_blt(t_381.clone(), t_379.clone())) | (__nm_blt(__nm_bsub(t_381.clone(), t_379.clone()), t_380.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_382 = (((__nm_btos(t_379.clone())) as u64)).wrapping_add(((__nm_btos(t_380.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_379.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_382)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_383 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_379)) as u64), ((__nm_btos(t_380)) as u64));
t_384 = Big::S(13i64);
t_385 = __nm_bofu(((__nm_sblen(&*(t_383.clone()))) as u128));
if (((__nm_blt(t_384.clone(), Big::S(0i64))) | (__nm_ble(t_385, t_384.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_386 = __nm_sbat(&*(t_383), ((__nm_btos(t_384)) as u64));
t_387 = __nm_bofu(((t_386) as u128));
t_388 = Big::S(45i64);
t_389 = __nm_beq(t_387, t_388);
t_390 = ((t_378) & (t_389));
t_391 = Big::S(1i64);
t_392 = Big::S(36i64);
t_393 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_391.clone(), Big::S(0i64))) | (((__nm_blt(t_392.clone(), Big::S(0i64))) | (((__nm_blt(t_393.clone(), t_391.clone())) | (__nm_blt(__nm_bsub(t_393.clone(), t_391.clone()), t_392.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_394 = (((__nm_btos(t_391.clone())) as u64)).wrapping_add(((__nm_btos(t_392.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_391.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_394)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_395 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_391)) as u64), ((__nm_btos(t_392)) as u64));
t_396 = Big::S(18i64);
t_397 = __nm_bofu(((__nm_sblen(&*(t_395.clone()))) as u128));
if (((__nm_blt(t_396.clone(), Big::S(0i64))) | (__nm_ble(t_397, t_396.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_398 = __nm_sbat(&*(t_395), ((__nm_btos(t_396)) as u64));
t_399 = __nm_bofu(((t_398) as u128));
t_400 = Big::S(45i64);
t_401 = __nm_beq(t_399, t_400);
t_402 = ((t_390) & (t_401));
t_403 = Big::S(1i64);
t_404 = Big::S(36i64);
t_405 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_403.clone(), Big::S(0i64))) | (((__nm_blt(t_404.clone(), Big::S(0i64))) | (((__nm_blt(t_405.clone(), t_403.clone())) | (__nm_blt(__nm_bsub(t_405.clone(), t_403.clone()), t_404.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_406 = (((__nm_btos(t_403.clone())) as u64)).wrapping_add(((__nm_btos(t_404.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_403.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_406)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_407 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_403)) as u64), ((__nm_btos(t_404)) as u64));
t_408 = Big::S(23i64);
t_409 = __nm_bofu(((__nm_sblen(&*(t_407.clone()))) as u128));
if (((__nm_blt(t_408.clone(), Big::S(0i64))) | (__nm_ble(t_409, t_408.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_410 = __nm_sbat(&*(t_407), ((__nm_btos(t_408)) as u64));
t_411 = __nm_bofu(((t_410) as u128));
t_412 = Big::S(45i64);
t_413 = __nm_beq(t_411, t_412);
t_414 = ((t_402) & (t_413));
if (t_414) != 0 {
t_438 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_415(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_439 = Big::S(1i64);
t_440 = Big::S(36i64);
t_441 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_439.clone(), Big::S(0i64))) | (((__nm_blt(t_440.clone(), Big::S(0i64))) | (((__nm_blt(t_441.clone(), t_439.clone())) | (__nm_blt(__nm_bsub(t_441.clone(), t_439.clone()), t_440.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_442 = (((__nm_btos(t_439.clone())) as u64)).wrapping_add(((__nm_btos(t_440.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_439.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_442)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_443 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_439)) as u64), ((__nm_btos(t_440)) as u64));
t_444 = Big::S(0i64);
t_445 = Big::S(8i64);
t_446 = __nm_bofu(((__nm_sblen(&*(t_443.clone()))) as u128));
if (((__nm_blt(t_444.clone(), Big::S(0i64))) | (((__nm_blt(t_445.clone(), Big::S(0i64))) | (((__nm_blt(t_446.clone(), t_444.clone())) | (__nm_blt(__nm_bsub(t_446.clone(), t_444.clone()), t_445.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_447 = (((__nm_btos(t_444.clone())) as u64)).wrapping_add(((__nm_btos(t_445.clone())) as u64));
if ((((((__nm_sbound(&*(t_443.clone()), ((__nm_btos(t_444.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_443.clone()), t_447)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_448 = __nm_sslice(&*(t_443), ((__nm_btos(t_444)) as u64), ((__nm_btos(t_445)) as u64));
t_449 = Big::S(1i64);
t_450 = Big::S(36i64);
t_451 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_449.clone(), Big::S(0i64))) | (((__nm_blt(t_450.clone(), Big::S(0i64))) | (((__nm_blt(t_451.clone(), t_449.clone())) | (__nm_blt(__nm_bsub(t_451.clone(), t_449.clone()), t_450.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_452 = (((__nm_btos(t_449.clone())) as u64)).wrapping_add(((__nm_btos(t_450.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_449.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_452)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_453 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_449)) as u64), ((__nm_btos(t_450)) as u64));
t_454 = Big::S(9i64);
t_455 = Big::S(4i64);
t_456 = __nm_bofu(((__nm_sblen(&*(t_453.clone()))) as u128));
if (((__nm_blt(t_454.clone(), Big::S(0i64))) | (((__nm_blt(t_455.clone(), Big::S(0i64))) | (((__nm_blt(t_456.clone(), t_454.clone())) | (__nm_blt(__nm_bsub(t_456.clone(), t_454.clone()), t_455.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_457 = (((__nm_btos(t_454.clone())) as u64)).wrapping_add(((__nm_btos(t_455.clone())) as u64));
if ((((((__nm_sbound(&*(t_453.clone()), ((__nm_btos(t_454.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_453.clone()), t_457)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_458 = __nm_sslice(&*(t_453), ((__nm_btos(t_454)) as u64), ((__nm_btos(t_455)) as u64));
t_459 = __nm_cat(&*(t_448), &*(t_458));
t_460 = Big::S(1i64);
t_461 = Big::S(36i64);
t_462 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_460.clone(), Big::S(0i64))) | (((__nm_blt(t_461.clone(), Big::S(0i64))) | (((__nm_blt(t_462.clone(), t_460.clone())) | (__nm_blt(__nm_bsub(t_462.clone(), t_460.clone()), t_461.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_463 = (((__nm_btos(t_460.clone())) as u64)).wrapping_add(((__nm_btos(t_461.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_460.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_463)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_464 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_460)) as u64), ((__nm_btos(t_461)) as u64));
t_465 = Big::S(14i64);
t_466 = Big::S(4i64);
t_467 = __nm_bofu(((__nm_sblen(&*(t_464.clone()))) as u128));
if (((__nm_blt(t_465.clone(), Big::S(0i64))) | (((__nm_blt(t_466.clone(), Big::S(0i64))) | (((__nm_blt(t_467.clone(), t_465.clone())) | (__nm_blt(__nm_bsub(t_467.clone(), t_465.clone()), t_466.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_468 = (((__nm_btos(t_465.clone())) as u64)).wrapping_add(((__nm_btos(t_466.clone())) as u64));
if ((((((__nm_sbound(&*(t_464.clone()), ((__nm_btos(t_465.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_464.clone()), t_468)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_469 = __nm_sslice(&*(t_464), ((__nm_btos(t_465)) as u64), ((__nm_btos(t_466)) as u64));
t_470 = __nm_cat(&*(t_459), &*(t_469));
t_471 = Big::S(1i64);
t_472 = Big::S(36i64);
t_473 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_471.clone(), Big::S(0i64))) | (((__nm_blt(t_472.clone(), Big::S(0i64))) | (((__nm_blt(t_473.clone(), t_471.clone())) | (__nm_blt(__nm_bsub(t_473.clone(), t_471.clone()), t_472.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_474 = (((__nm_btos(t_471.clone())) as u64)).wrapping_add(((__nm_btos(t_472.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_471.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_474)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_475 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_471)) as u64), ((__nm_btos(t_472)) as u64));
t_476 = Big::S(19i64);
t_477 = Big::S(4i64);
t_478 = __nm_bofu(((__nm_sblen(&*(t_475.clone()))) as u128));
if (((__nm_blt(t_476.clone(), Big::S(0i64))) | (((__nm_blt(t_477.clone(), Big::S(0i64))) | (((__nm_blt(t_478.clone(), t_476.clone())) | (__nm_blt(__nm_bsub(t_478.clone(), t_476.clone()), t_477.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_479 = (((__nm_btos(t_476.clone())) as u64)).wrapping_add(((__nm_btos(t_477.clone())) as u64));
if ((((((__nm_sbound(&*(t_475.clone()), ((__nm_btos(t_476.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_475.clone()), t_479)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_480 = __nm_sslice(&*(t_475), ((__nm_btos(t_476)) as u64), ((__nm_btos(t_477)) as u64));
t_481 = __nm_cat(&*(t_470), &*(t_480));
t_482 = Big::S(1i64);
t_483 = Big::S(36i64);
t_484 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_482.clone(), Big::S(0i64))) | (((__nm_blt(t_483.clone(), Big::S(0i64))) | (((__nm_blt(t_484.clone(), t_482.clone())) | (__nm_blt(__nm_bsub(t_484.clone(), t_482.clone()), t_483.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_485 = (((__nm_btos(t_482.clone())) as u64)).wrapping_add(((__nm_btos(t_483.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_482.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_485)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_486 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_482)) as u64), ((__nm_btos(t_483)) as u64));
t_487 = Big::S(24i64);
t_488 = Big::S(12i64);
t_489 = __nm_bofu(((__nm_sblen(&*(t_486.clone()))) as u128));
if (((__nm_blt(t_487.clone(), Big::S(0i64))) | (((__nm_blt(t_488.clone(), Big::S(0i64))) | (((__nm_blt(t_489.clone(), t_487.clone())) | (__nm_blt(__nm_bsub(t_489.clone(), t_487.clone()), t_488.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_490 = (((__nm_btos(t_487.clone())) as u64)).wrapping_add(((__nm_btos(t_488.clone())) as u64));
if ((((((__nm_sbound(&*(t_486.clone()), ((__nm_btos(t_487.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_486.clone()), t_490)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_491 = __nm_sslice(&*(t_486), ((__nm_btos(t_487)) as u64), ((__nm_btos(t_488)) as u64));
t_492 = __nm_cat(&*(t_481), &*(t_491));
t_493 = k_std_str_bytes_33c0a508(t_492);
t_494 = k_std_array_all_2c953a97_u(t_438, t_493);
if (t_494) != 0 {
t_495 = Big::S(1i64);
t_496 = Big::S(36i64);
t_497 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_495.clone(), Big::S(0i64))) | (((__nm_blt(t_496.clone(), Big::S(0i64))) | (((__nm_blt(t_497.clone(), t_495.clone())) | (__nm_blt(__nm_bsub(t_497.clone(), t_495.clone()), t_496.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_498 = (((__nm_btos(t_495.clone())) as u64)).wrapping_add(((__nm_btos(t_496.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_495.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_498)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_499 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_495)) as u64), ((__nm_btos(t_496)) as u64));
t_500 = Big::S(0i64);
t_501 = Big::S(8i64);
t_502 = __nm_bofu(((__nm_sblen(&*(t_499.clone()))) as u128));
if (((__nm_blt(t_500.clone(), Big::S(0i64))) | (((__nm_blt(t_501.clone(), Big::S(0i64))) | (((__nm_blt(t_502.clone(), t_500.clone())) | (__nm_blt(__nm_bsub(t_502.clone(), t_500.clone()), t_501.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_503 = (((__nm_btos(t_500.clone())) as u64)).wrapping_add(((__nm_btos(t_501.clone())) as u64));
if ((((((__nm_sbound(&*(t_499.clone()), ((__nm_btos(t_500.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_499.clone()), t_503)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_504 = __nm_sslice(&*(t_499), ((__nm_btos(t_500)) as u64), ((__nm_btos(t_501)) as u64));
t_505 = Big::S(1i64);
t_506 = Big::S(36i64);
t_507 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_505.clone(), Big::S(0i64))) | (((__nm_blt(t_506.clone(), Big::S(0i64))) | (((__nm_blt(t_507.clone(), t_505.clone())) | (__nm_blt(__nm_bsub(t_507.clone(), t_505.clone()), t_506.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_508 = (((__nm_btos(t_505.clone())) as u64)).wrapping_add(((__nm_btos(t_506.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_505.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_508)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_509 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_505)) as u64), ((__nm_btos(t_506)) as u64));
t_510 = Big::S(9i64);
t_511 = Big::S(4i64);
t_512 = __nm_bofu(((__nm_sblen(&*(t_509.clone()))) as u128));
if (((__nm_blt(t_510.clone(), Big::S(0i64))) | (((__nm_blt(t_511.clone(), Big::S(0i64))) | (((__nm_blt(t_512.clone(), t_510.clone())) | (__nm_blt(__nm_bsub(t_512.clone(), t_510.clone()), t_511.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_513 = (((__nm_btos(t_510.clone())) as u64)).wrapping_add(((__nm_btos(t_511.clone())) as u64));
if ((((((__nm_sbound(&*(t_509.clone()), ((__nm_btos(t_510.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_509.clone()), t_513)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_514 = __nm_sslice(&*(t_509), ((__nm_btos(t_510)) as u64), ((__nm_btos(t_511)) as u64));
t_515 = __nm_cat(&*(t_504), &*(t_514));
t_516 = Big::S(1i64);
t_517 = Big::S(36i64);
t_518 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_516.clone(), Big::S(0i64))) | (((__nm_blt(t_517.clone(), Big::S(0i64))) | (((__nm_blt(t_518.clone(), t_516.clone())) | (__nm_blt(__nm_bsub(t_518.clone(), t_516.clone()), t_517.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_519 = (((__nm_btos(t_516.clone())) as u64)).wrapping_add(((__nm_btos(t_517.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_516.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_519)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_520 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_516)) as u64), ((__nm_btos(t_517)) as u64));
t_521 = Big::S(14i64);
t_522 = Big::S(4i64);
t_523 = __nm_bofu(((__nm_sblen(&*(t_520.clone()))) as u128));
if (((__nm_blt(t_521.clone(), Big::S(0i64))) | (((__nm_blt(t_522.clone(), Big::S(0i64))) | (((__nm_blt(t_523.clone(), t_521.clone())) | (__nm_blt(__nm_bsub(t_523.clone(), t_521.clone()), t_522.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_524 = (((__nm_btos(t_521.clone())) as u64)).wrapping_add(((__nm_btos(t_522.clone())) as u64));
if ((((((__nm_sbound(&*(t_520.clone()), ((__nm_btos(t_521.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_520.clone()), t_524)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_525 = __nm_sslice(&*(t_520), ((__nm_btos(t_521)) as u64), ((__nm_btos(t_522)) as u64));
t_526 = __nm_cat(&*(t_515), &*(t_525));
t_527 = Big::S(1i64);
t_528 = Big::S(36i64);
t_529 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_527.clone(), Big::S(0i64))) | (((__nm_blt(t_528.clone(), Big::S(0i64))) | (((__nm_blt(t_529.clone(), t_527.clone())) | (__nm_blt(__nm_bsub(t_529.clone(), t_527.clone()), t_528.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_530 = (((__nm_btos(t_527.clone())) as u64)).wrapping_add(((__nm_btos(t_528.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_527.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_530)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_531 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_527)) as u64), ((__nm_btos(t_528)) as u64));
t_532 = Big::S(19i64);
t_533 = Big::S(4i64);
t_534 = __nm_bofu(((__nm_sblen(&*(t_531.clone()))) as u128));
if (((__nm_blt(t_532.clone(), Big::S(0i64))) | (((__nm_blt(t_533.clone(), Big::S(0i64))) | (((__nm_blt(t_534.clone(), t_532.clone())) | (__nm_blt(__nm_bsub(t_534.clone(), t_532.clone()), t_533.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_535 = (((__nm_btos(t_532.clone())) as u64)).wrapping_add(((__nm_btos(t_533.clone())) as u64));
if ((((((__nm_sbound(&*(t_531.clone()), ((__nm_btos(t_532.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_531.clone()), t_535)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_536 = __nm_sslice(&*(t_531), ((__nm_btos(t_532)) as u64), ((__nm_btos(t_533)) as u64));
t_537 = __nm_cat(&*(t_526), &*(t_536));
t_538 = Big::S(1i64);
t_539 = Big::S(36i64);
t_540 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_538.clone(), Big::S(0i64))) | (((__nm_blt(t_539.clone(), Big::S(0i64))) | (((__nm_blt(t_540.clone(), t_538.clone())) | (__nm_blt(__nm_bsub(t_540.clone(), t_538.clone()), t_539.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_541 = (((__nm_btos(t_538.clone())) as u64)).wrapping_add(((__nm_btos(t_539.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_538.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_541)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_542 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_538)) as u64), ((__nm_btos(t_539)) as u64));
t_543 = Big::S(24i64);
t_544 = Big::S(12i64);
t_545 = __nm_bofu(((__nm_sblen(&*(t_542.clone()))) as u128));
if (((__nm_blt(t_543.clone(), Big::S(0i64))) | (((__nm_blt(t_544.clone(), Big::S(0i64))) | (((__nm_blt(t_545.clone(), t_543.clone())) | (__nm_blt(__nm_bsub(t_545.clone(), t_543.clone()), t_544.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_546 = (((__nm_btos(t_543.clone())) as u64)).wrapping_add(((__nm_btos(t_544.clone())) as u64));
if ((((((__nm_sbound(&*(t_542.clone()), ((__nm_btos(t_543.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_542.clone()), t_546)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_547 = __nm_sslice(&*(t_542), ((__nm_btos(t_543)) as u64), ((__nm_btos(t_544)) as u64));
t_548 = __nm_cat(&*(t_537), &*(t_547));
t_549 = k_std_str_lower_ascii_e68674d5(t_548);
t_550 = Big::S(0i64);
t_551 = Big::S(8i64);
t_552 = __nm_bofu(((__nm_sblen(&*(t_549.clone()))) as u128));
if (((__nm_blt(t_550.clone(), Big::S(0i64))) | (((__nm_blt(t_551.clone(), Big::S(0i64))) | (((__nm_blt(t_552.clone(), t_550.clone())) | (__nm_blt(__nm_bsub(t_552.clone(), t_550.clone()), t_551.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_553 = (((__nm_btos(t_550.clone())) as u64)).wrapping_add(((__nm_btos(t_551.clone())) as u64));
if ((((((__nm_sbound(&*(t_549.clone()), ((__nm_btos(t_550.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_549.clone()), t_553)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_554 = __nm_sslice(&*(t_549), ((__nm_btos(t_550)) as u64), ((__nm_btos(t_551)) as u64));
t_555 = __nm_cat(&*(t_554), &*(Arc::<str>::from("-")));
t_556 = Big::S(1i64);
t_557 = Big::S(36i64);
t_558 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_556.clone(), Big::S(0i64))) | (((__nm_blt(t_557.clone(), Big::S(0i64))) | (((__nm_blt(t_558.clone(), t_556.clone())) | (__nm_blt(__nm_bsub(t_558.clone(), t_556.clone()), t_557.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_559 = (((__nm_btos(t_556.clone())) as u64)).wrapping_add(((__nm_btos(t_557.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_556.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_559)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_560 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_556)) as u64), ((__nm_btos(t_557)) as u64));
t_561 = Big::S(0i64);
t_562 = Big::S(8i64);
t_563 = __nm_bofu(((__nm_sblen(&*(t_560.clone()))) as u128));
if (((__nm_blt(t_561.clone(), Big::S(0i64))) | (((__nm_blt(t_562.clone(), Big::S(0i64))) | (((__nm_blt(t_563.clone(), t_561.clone())) | (__nm_blt(__nm_bsub(t_563.clone(), t_561.clone()), t_562.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_564 = (((__nm_btos(t_561.clone())) as u64)).wrapping_add(((__nm_btos(t_562.clone())) as u64));
if ((((((__nm_sbound(&*(t_560.clone()), ((__nm_btos(t_561.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_560.clone()), t_564)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_565 = __nm_sslice(&*(t_560), ((__nm_btos(t_561)) as u64), ((__nm_btos(t_562)) as u64));
t_566 = Big::S(1i64);
t_567 = Big::S(36i64);
t_568 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_566.clone(), Big::S(0i64))) | (((__nm_blt(t_567.clone(), Big::S(0i64))) | (((__nm_blt(t_568.clone(), t_566.clone())) | (__nm_blt(__nm_bsub(t_568.clone(), t_566.clone()), t_567.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_569 = (((__nm_btos(t_566.clone())) as u64)).wrapping_add(((__nm_btos(t_567.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_566.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_569)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_570 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_566)) as u64), ((__nm_btos(t_567)) as u64));
t_571 = Big::S(9i64);
t_572 = Big::S(4i64);
t_573 = __nm_bofu(((__nm_sblen(&*(t_570.clone()))) as u128));
if (((__nm_blt(t_571.clone(), Big::S(0i64))) | (((__nm_blt(t_572.clone(), Big::S(0i64))) | (((__nm_blt(t_573.clone(), t_571.clone())) | (__nm_blt(__nm_bsub(t_573.clone(), t_571.clone()), t_572.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_574 = (((__nm_btos(t_571.clone())) as u64)).wrapping_add(((__nm_btos(t_572.clone())) as u64));
if ((((((__nm_sbound(&*(t_570.clone()), ((__nm_btos(t_571.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_570.clone()), t_574)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_575 = __nm_sslice(&*(t_570), ((__nm_btos(t_571)) as u64), ((__nm_btos(t_572)) as u64));
t_576 = __nm_cat(&*(t_565), &*(t_575));
t_577 = Big::S(1i64);
t_578 = Big::S(36i64);
t_579 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_577.clone(), Big::S(0i64))) | (((__nm_blt(t_578.clone(), Big::S(0i64))) | (((__nm_blt(t_579.clone(), t_577.clone())) | (__nm_blt(__nm_bsub(t_579.clone(), t_577.clone()), t_578.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_580 = (((__nm_btos(t_577.clone())) as u64)).wrapping_add(((__nm_btos(t_578.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_577.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_580)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_581 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_577)) as u64), ((__nm_btos(t_578)) as u64));
t_582 = Big::S(14i64);
t_583 = Big::S(4i64);
t_584 = __nm_bofu(((__nm_sblen(&*(t_581.clone()))) as u128));
if (((__nm_blt(t_582.clone(), Big::S(0i64))) | (((__nm_blt(t_583.clone(), Big::S(0i64))) | (((__nm_blt(t_584.clone(), t_582.clone())) | (__nm_blt(__nm_bsub(t_584.clone(), t_582.clone()), t_583.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_585 = (((__nm_btos(t_582.clone())) as u64)).wrapping_add(((__nm_btos(t_583.clone())) as u64));
if ((((((__nm_sbound(&*(t_581.clone()), ((__nm_btos(t_582.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_581.clone()), t_585)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_586 = __nm_sslice(&*(t_581), ((__nm_btos(t_582)) as u64), ((__nm_btos(t_583)) as u64));
t_587 = __nm_cat(&*(t_576), &*(t_586));
t_588 = Big::S(1i64);
t_589 = Big::S(36i64);
t_590 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_588.clone(), Big::S(0i64))) | (((__nm_blt(t_589.clone(), Big::S(0i64))) | (((__nm_blt(t_590.clone(), t_588.clone())) | (__nm_blt(__nm_bsub(t_590.clone(), t_588.clone()), t_589.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_591 = (((__nm_btos(t_588.clone())) as u64)).wrapping_add(((__nm_btos(t_589.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_588.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_591)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_592 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_588)) as u64), ((__nm_btos(t_589)) as u64));
t_593 = Big::S(19i64);
t_594 = Big::S(4i64);
t_595 = __nm_bofu(((__nm_sblen(&*(t_592.clone()))) as u128));
if (((__nm_blt(t_593.clone(), Big::S(0i64))) | (((__nm_blt(t_594.clone(), Big::S(0i64))) | (((__nm_blt(t_595.clone(), t_593.clone())) | (__nm_blt(__nm_bsub(t_595.clone(), t_593.clone()), t_594.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_596 = (((__nm_btos(t_593.clone())) as u64)).wrapping_add(((__nm_btos(t_594.clone())) as u64));
if ((((((__nm_sbound(&*(t_592.clone()), ((__nm_btos(t_593.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_592.clone()), t_596)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_597 = __nm_sslice(&*(t_592), ((__nm_btos(t_593)) as u64), ((__nm_btos(t_594)) as u64));
t_598 = __nm_cat(&*(t_587), &*(t_597));
t_599 = Big::S(1i64);
t_600 = Big::S(36i64);
t_601 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_599.clone(), Big::S(0i64))) | (((__nm_blt(t_600.clone(), Big::S(0i64))) | (((__nm_blt(t_601.clone(), t_599.clone())) | (__nm_blt(__nm_bsub(t_601.clone(), t_599.clone()), t_600.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_602 = (((__nm_btos(t_599.clone())) as u64)).wrapping_add(((__nm_btos(t_600.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_599.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_602)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_603 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_599)) as u64), ((__nm_btos(t_600)) as u64));
t_604 = Big::S(24i64);
t_605 = Big::S(12i64);
t_606 = __nm_bofu(((__nm_sblen(&*(t_603.clone()))) as u128));
if (((__nm_blt(t_604.clone(), Big::S(0i64))) | (((__nm_blt(t_605.clone(), Big::S(0i64))) | (((__nm_blt(t_606.clone(), t_604.clone())) | (__nm_blt(__nm_bsub(t_606.clone(), t_604.clone()), t_605.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_607 = (((__nm_btos(t_604.clone())) as u64)).wrapping_add(((__nm_btos(t_605.clone())) as u64));
if ((((((__nm_sbound(&*(t_603.clone()), ((__nm_btos(t_604.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_603.clone()), t_607)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_608 = __nm_sslice(&*(t_603), ((__nm_btos(t_604)) as u64), ((__nm_btos(t_605)) as u64));
t_609 = __nm_cat(&*(t_598), &*(t_608));
t_610 = k_std_str_lower_ascii_e68674d5(t_609);
t_611 = Big::S(8i64);
t_612 = Big::S(4i64);
t_613 = __nm_bofu(((__nm_sblen(&*(t_610.clone()))) as u128));
if (((__nm_blt(t_611.clone(), Big::S(0i64))) | (((__nm_blt(t_612.clone(), Big::S(0i64))) | (((__nm_blt(t_613.clone(), t_611.clone())) | (__nm_blt(__nm_bsub(t_613.clone(), t_611.clone()), t_612.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_614 = (((__nm_btos(t_611.clone())) as u64)).wrapping_add(((__nm_btos(t_612.clone())) as u64));
if ((((((__nm_sbound(&*(t_610.clone()), ((__nm_btos(t_611.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_610.clone()), t_614)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_615 = __nm_sslice(&*(t_610), ((__nm_btos(t_611)) as u64), ((__nm_btos(t_612)) as u64));
t_616 = __nm_cat(&*(t_555), &*(t_615));
t_617 = __nm_cat(&*(t_616), &*(Arc::<str>::from("-")));
t_618 = Big::S(1i64);
t_619 = Big::S(36i64);
t_620 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_618.clone(), Big::S(0i64))) | (((__nm_blt(t_619.clone(), Big::S(0i64))) | (((__nm_blt(t_620.clone(), t_618.clone())) | (__nm_blt(__nm_bsub(t_620.clone(), t_618.clone()), t_619.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_621 = (((__nm_btos(t_618.clone())) as u64)).wrapping_add(((__nm_btos(t_619.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_618.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_621)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_622 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_618)) as u64), ((__nm_btos(t_619)) as u64));
t_623 = Big::S(0i64);
t_624 = Big::S(8i64);
t_625 = __nm_bofu(((__nm_sblen(&*(t_622.clone()))) as u128));
if (((__nm_blt(t_623.clone(), Big::S(0i64))) | (((__nm_blt(t_624.clone(), Big::S(0i64))) | (((__nm_blt(t_625.clone(), t_623.clone())) | (__nm_blt(__nm_bsub(t_625.clone(), t_623.clone()), t_624.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_626 = (((__nm_btos(t_623.clone())) as u64)).wrapping_add(((__nm_btos(t_624.clone())) as u64));
if ((((((__nm_sbound(&*(t_622.clone()), ((__nm_btos(t_623.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_622.clone()), t_626)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_627 = __nm_sslice(&*(t_622), ((__nm_btos(t_623)) as u64), ((__nm_btos(t_624)) as u64));
t_628 = Big::S(1i64);
t_629 = Big::S(36i64);
t_630 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_628.clone(), Big::S(0i64))) | (((__nm_blt(t_629.clone(), Big::S(0i64))) | (((__nm_blt(t_630.clone(), t_628.clone())) | (__nm_blt(__nm_bsub(t_630.clone(), t_628.clone()), t_629.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_631 = (((__nm_btos(t_628.clone())) as u64)).wrapping_add(((__nm_btos(t_629.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_628.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_631)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_632 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_628)) as u64), ((__nm_btos(t_629)) as u64));
t_633 = Big::S(9i64);
t_634 = Big::S(4i64);
t_635 = __nm_bofu(((__nm_sblen(&*(t_632.clone()))) as u128));
if (((__nm_blt(t_633.clone(), Big::S(0i64))) | (((__nm_blt(t_634.clone(), Big::S(0i64))) | (((__nm_blt(t_635.clone(), t_633.clone())) | (__nm_blt(__nm_bsub(t_635.clone(), t_633.clone()), t_634.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_636 = (((__nm_btos(t_633.clone())) as u64)).wrapping_add(((__nm_btos(t_634.clone())) as u64));
if ((((((__nm_sbound(&*(t_632.clone()), ((__nm_btos(t_633.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_632.clone()), t_636)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_637 = __nm_sslice(&*(t_632), ((__nm_btos(t_633)) as u64), ((__nm_btos(t_634)) as u64));
t_638 = __nm_cat(&*(t_627), &*(t_637));
t_639 = Big::S(1i64);
t_640 = Big::S(36i64);
t_641 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_639.clone(), Big::S(0i64))) | (((__nm_blt(t_640.clone(), Big::S(0i64))) | (((__nm_blt(t_641.clone(), t_639.clone())) | (__nm_blt(__nm_bsub(t_641.clone(), t_639.clone()), t_640.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_642 = (((__nm_btos(t_639.clone())) as u64)).wrapping_add(((__nm_btos(t_640.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_639.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_642)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_643 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_639)) as u64), ((__nm_btos(t_640)) as u64));
t_644 = Big::S(14i64);
t_645 = Big::S(4i64);
t_646 = __nm_bofu(((__nm_sblen(&*(t_643.clone()))) as u128));
if (((__nm_blt(t_644.clone(), Big::S(0i64))) | (((__nm_blt(t_645.clone(), Big::S(0i64))) | (((__nm_blt(t_646.clone(), t_644.clone())) | (__nm_blt(__nm_bsub(t_646.clone(), t_644.clone()), t_645.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_647 = (((__nm_btos(t_644.clone())) as u64)).wrapping_add(((__nm_btos(t_645.clone())) as u64));
if ((((((__nm_sbound(&*(t_643.clone()), ((__nm_btos(t_644.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_643.clone()), t_647)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_648 = __nm_sslice(&*(t_643), ((__nm_btos(t_644)) as u64), ((__nm_btos(t_645)) as u64));
t_649 = __nm_cat(&*(t_638), &*(t_648));
t_650 = Big::S(1i64);
t_651 = Big::S(36i64);
t_652 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_650.clone(), Big::S(0i64))) | (((__nm_blt(t_651.clone(), Big::S(0i64))) | (((__nm_blt(t_652.clone(), t_650.clone())) | (__nm_blt(__nm_bsub(t_652.clone(), t_650.clone()), t_651.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_653 = (((__nm_btos(t_650.clone())) as u64)).wrapping_add(((__nm_btos(t_651.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_650.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_653)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_654 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_650)) as u64), ((__nm_btos(t_651)) as u64));
t_655 = Big::S(19i64);
t_656 = Big::S(4i64);
t_657 = __nm_bofu(((__nm_sblen(&*(t_654.clone()))) as u128));
if (((__nm_blt(t_655.clone(), Big::S(0i64))) | (((__nm_blt(t_656.clone(), Big::S(0i64))) | (((__nm_blt(t_657.clone(), t_655.clone())) | (__nm_blt(__nm_bsub(t_657.clone(), t_655.clone()), t_656.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_658 = (((__nm_btos(t_655.clone())) as u64)).wrapping_add(((__nm_btos(t_656.clone())) as u64));
if ((((((__nm_sbound(&*(t_654.clone()), ((__nm_btos(t_655.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_654.clone()), t_658)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_659 = __nm_sslice(&*(t_654), ((__nm_btos(t_655)) as u64), ((__nm_btos(t_656)) as u64));
t_660 = __nm_cat(&*(t_649), &*(t_659));
t_661 = Big::S(1i64);
t_662 = Big::S(36i64);
t_663 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_661.clone(), Big::S(0i64))) | (((__nm_blt(t_662.clone(), Big::S(0i64))) | (((__nm_blt(t_663.clone(), t_661.clone())) | (__nm_blt(__nm_bsub(t_663.clone(), t_661.clone()), t_662.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_664 = (((__nm_btos(t_661.clone())) as u64)).wrapping_add(((__nm_btos(t_662.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_661.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_664)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_665 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_661)) as u64), ((__nm_btos(t_662)) as u64));
t_666 = Big::S(24i64);
t_667 = Big::S(12i64);
t_668 = __nm_bofu(((__nm_sblen(&*(t_665.clone()))) as u128));
if (((__nm_blt(t_666.clone(), Big::S(0i64))) | (((__nm_blt(t_667.clone(), Big::S(0i64))) | (((__nm_blt(t_668.clone(), t_666.clone())) | (__nm_blt(__nm_bsub(t_668.clone(), t_666.clone()), t_667.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_669 = (((__nm_btos(t_666.clone())) as u64)).wrapping_add(((__nm_btos(t_667.clone())) as u64));
if ((((((__nm_sbound(&*(t_665.clone()), ((__nm_btos(t_666.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_665.clone()), t_669)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_670 = __nm_sslice(&*(t_665), ((__nm_btos(t_666)) as u64), ((__nm_btos(t_667)) as u64));
t_671 = __nm_cat(&*(t_660), &*(t_670));
t_672 = k_std_str_lower_ascii_e68674d5(t_671);
t_673 = Big::S(12i64);
t_674 = Big::S(4i64);
t_675 = __nm_bofu(((__nm_sblen(&*(t_672.clone()))) as u128));
if (((__nm_blt(t_673.clone(), Big::S(0i64))) | (((__nm_blt(t_674.clone(), Big::S(0i64))) | (((__nm_blt(t_675.clone(), t_673.clone())) | (__nm_blt(__nm_bsub(t_675.clone(), t_673.clone()), t_674.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_676 = (((__nm_btos(t_673.clone())) as u64)).wrapping_add(((__nm_btos(t_674.clone())) as u64));
if ((((((__nm_sbound(&*(t_672.clone()), ((__nm_btos(t_673.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_672.clone()), t_676)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_677 = __nm_sslice(&*(t_672), ((__nm_btos(t_673)) as u64), ((__nm_btos(t_674)) as u64));
t_678 = __nm_cat(&*(t_617), &*(t_677));
t_679 = __nm_cat(&*(t_678), &*(Arc::<str>::from("-")));
t_680 = Big::S(1i64);
t_681 = Big::S(36i64);
t_682 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_680.clone(), Big::S(0i64))) | (((__nm_blt(t_681.clone(), Big::S(0i64))) | (((__nm_blt(t_682.clone(), t_680.clone())) | (__nm_blt(__nm_bsub(t_682.clone(), t_680.clone()), t_681.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_683 = (((__nm_btos(t_680.clone())) as u64)).wrapping_add(((__nm_btos(t_681.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_680.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_683)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_684 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_680)) as u64), ((__nm_btos(t_681)) as u64));
t_685 = Big::S(0i64);
t_686 = Big::S(8i64);
t_687 = __nm_bofu(((__nm_sblen(&*(t_684.clone()))) as u128));
if (((__nm_blt(t_685.clone(), Big::S(0i64))) | (((__nm_blt(t_686.clone(), Big::S(0i64))) | (((__nm_blt(t_687.clone(), t_685.clone())) | (__nm_blt(__nm_bsub(t_687.clone(), t_685.clone()), t_686.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_688 = (((__nm_btos(t_685.clone())) as u64)).wrapping_add(((__nm_btos(t_686.clone())) as u64));
if ((((((__nm_sbound(&*(t_684.clone()), ((__nm_btos(t_685.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_684.clone()), t_688)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_689 = __nm_sslice(&*(t_684), ((__nm_btos(t_685)) as u64), ((__nm_btos(t_686)) as u64));
t_690 = Big::S(1i64);
t_691 = Big::S(36i64);
t_692 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_690.clone(), Big::S(0i64))) | (((__nm_blt(t_691.clone(), Big::S(0i64))) | (((__nm_blt(t_692.clone(), t_690.clone())) | (__nm_blt(__nm_bsub(t_692.clone(), t_690.clone()), t_691.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_693 = (((__nm_btos(t_690.clone())) as u64)).wrapping_add(((__nm_btos(t_691.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_690.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_693)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_694 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_690)) as u64), ((__nm_btos(t_691)) as u64));
t_695 = Big::S(9i64);
t_696 = Big::S(4i64);
t_697 = __nm_bofu(((__nm_sblen(&*(t_694.clone()))) as u128));
if (((__nm_blt(t_695.clone(), Big::S(0i64))) | (((__nm_blt(t_696.clone(), Big::S(0i64))) | (((__nm_blt(t_697.clone(), t_695.clone())) | (__nm_blt(__nm_bsub(t_697.clone(), t_695.clone()), t_696.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_698 = (((__nm_btos(t_695.clone())) as u64)).wrapping_add(((__nm_btos(t_696.clone())) as u64));
if ((((((__nm_sbound(&*(t_694.clone()), ((__nm_btos(t_695.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_694.clone()), t_698)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_699 = __nm_sslice(&*(t_694), ((__nm_btos(t_695)) as u64), ((__nm_btos(t_696)) as u64));
t_700 = __nm_cat(&*(t_689), &*(t_699));
t_701 = Big::S(1i64);
t_702 = Big::S(36i64);
t_703 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_701.clone(), Big::S(0i64))) | (((__nm_blt(t_702.clone(), Big::S(0i64))) | (((__nm_blt(t_703.clone(), t_701.clone())) | (__nm_blt(__nm_bsub(t_703.clone(), t_701.clone()), t_702.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_704 = (((__nm_btos(t_701.clone())) as u64)).wrapping_add(((__nm_btos(t_702.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_701.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_704)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_705 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_701)) as u64), ((__nm_btos(t_702)) as u64));
t_706 = Big::S(14i64);
t_707 = Big::S(4i64);
t_708 = __nm_bofu(((__nm_sblen(&*(t_705.clone()))) as u128));
if (((__nm_blt(t_706.clone(), Big::S(0i64))) | (((__nm_blt(t_707.clone(), Big::S(0i64))) | (((__nm_blt(t_708.clone(), t_706.clone())) | (__nm_blt(__nm_bsub(t_708.clone(), t_706.clone()), t_707.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_709 = (((__nm_btos(t_706.clone())) as u64)).wrapping_add(((__nm_btos(t_707.clone())) as u64));
if ((((((__nm_sbound(&*(t_705.clone()), ((__nm_btos(t_706.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_705.clone()), t_709)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_710 = __nm_sslice(&*(t_705), ((__nm_btos(t_706)) as u64), ((__nm_btos(t_707)) as u64));
t_711 = __nm_cat(&*(t_700), &*(t_710));
t_712 = Big::S(1i64);
t_713 = Big::S(36i64);
t_714 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_712.clone(), Big::S(0i64))) | (((__nm_blt(t_713.clone(), Big::S(0i64))) | (((__nm_blt(t_714.clone(), t_712.clone())) | (__nm_blt(__nm_bsub(t_714.clone(), t_712.clone()), t_713.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_715 = (((__nm_btos(t_712.clone())) as u64)).wrapping_add(((__nm_btos(t_713.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_712.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_715)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_716 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_712)) as u64), ((__nm_btos(t_713)) as u64));
t_717 = Big::S(19i64);
t_718 = Big::S(4i64);
t_719 = __nm_bofu(((__nm_sblen(&*(t_716.clone()))) as u128));
if (((__nm_blt(t_717.clone(), Big::S(0i64))) | (((__nm_blt(t_718.clone(), Big::S(0i64))) | (((__nm_blt(t_719.clone(), t_717.clone())) | (__nm_blt(__nm_bsub(t_719.clone(), t_717.clone()), t_718.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_720 = (((__nm_btos(t_717.clone())) as u64)).wrapping_add(((__nm_btos(t_718.clone())) as u64));
if ((((((__nm_sbound(&*(t_716.clone()), ((__nm_btos(t_717.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_716.clone()), t_720)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_721 = __nm_sslice(&*(t_716), ((__nm_btos(t_717)) as u64), ((__nm_btos(t_718)) as u64));
t_722 = __nm_cat(&*(t_711), &*(t_721));
t_723 = Big::S(1i64);
t_724 = Big::S(36i64);
t_725 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_723.clone(), Big::S(0i64))) | (((__nm_blt(t_724.clone(), Big::S(0i64))) | (((__nm_blt(t_725.clone(), t_723.clone())) | (__nm_blt(__nm_bsub(t_725.clone(), t_723.clone()), t_724.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_726 = (((__nm_btos(t_723.clone())) as u64)).wrapping_add(((__nm_btos(t_724.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_723.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_726)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_727 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_723)) as u64), ((__nm_btos(t_724)) as u64));
t_728 = Big::S(24i64);
t_729 = Big::S(12i64);
t_730 = __nm_bofu(((__nm_sblen(&*(t_727.clone()))) as u128));
if (((__nm_blt(t_728.clone(), Big::S(0i64))) | (((__nm_blt(t_729.clone(), Big::S(0i64))) | (((__nm_blt(t_730.clone(), t_728.clone())) | (__nm_blt(__nm_bsub(t_730.clone(), t_728.clone()), t_729.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_731 = (((__nm_btos(t_728.clone())) as u64)).wrapping_add(((__nm_btos(t_729.clone())) as u64));
if ((((((__nm_sbound(&*(t_727.clone()), ((__nm_btos(t_728.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_727.clone()), t_731)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_732 = __nm_sslice(&*(t_727), ((__nm_btos(t_728)) as u64), ((__nm_btos(t_729)) as u64));
t_733 = __nm_cat(&*(t_722), &*(t_732));
t_734 = k_std_str_lower_ascii_e68674d5(t_733);
t_735 = Big::S(16i64);
t_736 = Big::S(4i64);
t_737 = __nm_bofu(((__nm_sblen(&*(t_734.clone()))) as u128));
if (((__nm_blt(t_735.clone(), Big::S(0i64))) | (((__nm_blt(t_736.clone(), Big::S(0i64))) | (((__nm_blt(t_737.clone(), t_735.clone())) | (__nm_blt(__nm_bsub(t_737.clone(), t_735.clone()), t_736.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_738 = (((__nm_btos(t_735.clone())) as u64)).wrapping_add(((__nm_btos(t_736.clone())) as u64));
if ((((((__nm_sbound(&*(t_734.clone()), ((__nm_btos(t_735.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_734.clone()), t_738)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_739 = __nm_sslice(&*(t_734), ((__nm_btos(t_735)) as u64), ((__nm_btos(t_736)) as u64));
t_740 = __nm_cat(&*(t_679), &*(t_739));
t_741 = __nm_cat(&*(t_740), &*(Arc::<str>::from("-")));
t_742 = Big::S(1i64);
t_743 = Big::S(36i64);
t_744 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_742.clone(), Big::S(0i64))) | (((__nm_blt(t_743.clone(), Big::S(0i64))) | (((__nm_blt(t_744.clone(), t_742.clone())) | (__nm_blt(__nm_bsub(t_744.clone(), t_742.clone()), t_743.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_745 = (((__nm_btos(t_742.clone())) as u64)).wrapping_add(((__nm_btos(t_743.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_742.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_745)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_746 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_742)) as u64), ((__nm_btos(t_743)) as u64));
t_747 = Big::S(0i64);
t_748 = Big::S(8i64);
t_749 = __nm_bofu(((__nm_sblen(&*(t_746.clone()))) as u128));
if (((__nm_blt(t_747.clone(), Big::S(0i64))) | (((__nm_blt(t_748.clone(), Big::S(0i64))) | (((__nm_blt(t_749.clone(), t_747.clone())) | (__nm_blt(__nm_bsub(t_749.clone(), t_747.clone()), t_748.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_750 = (((__nm_btos(t_747.clone())) as u64)).wrapping_add(((__nm_btos(t_748.clone())) as u64));
if ((((((__nm_sbound(&*(t_746.clone()), ((__nm_btos(t_747.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_746.clone()), t_750)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_751 = __nm_sslice(&*(t_746), ((__nm_btos(t_747)) as u64), ((__nm_btos(t_748)) as u64));
t_752 = Big::S(1i64);
t_753 = Big::S(36i64);
t_754 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_752.clone(), Big::S(0i64))) | (((__nm_blt(t_753.clone(), Big::S(0i64))) | (((__nm_blt(t_754.clone(), t_752.clone())) | (__nm_blt(__nm_bsub(t_754.clone(), t_752.clone()), t_753.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_755 = (((__nm_btos(t_752.clone())) as u64)).wrapping_add(((__nm_btos(t_753.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_752.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_755)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_756 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_752)) as u64), ((__nm_btos(t_753)) as u64));
t_757 = Big::S(9i64);
t_758 = Big::S(4i64);
t_759 = __nm_bofu(((__nm_sblen(&*(t_756.clone()))) as u128));
if (((__nm_blt(t_757.clone(), Big::S(0i64))) | (((__nm_blt(t_758.clone(), Big::S(0i64))) | (((__nm_blt(t_759.clone(), t_757.clone())) | (__nm_blt(__nm_bsub(t_759.clone(), t_757.clone()), t_758.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_760 = (((__nm_btos(t_757.clone())) as u64)).wrapping_add(((__nm_btos(t_758.clone())) as u64));
if ((((((__nm_sbound(&*(t_756.clone()), ((__nm_btos(t_757.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_756.clone()), t_760)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_761 = __nm_sslice(&*(t_756), ((__nm_btos(t_757)) as u64), ((__nm_btos(t_758)) as u64));
t_762 = __nm_cat(&*(t_751), &*(t_761));
t_763 = Big::S(1i64);
t_764 = Big::S(36i64);
t_765 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_763.clone(), Big::S(0i64))) | (((__nm_blt(t_764.clone(), Big::S(0i64))) | (((__nm_blt(t_765.clone(), t_763.clone())) | (__nm_blt(__nm_bsub(t_765.clone(), t_763.clone()), t_764.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_766 = (((__nm_btos(t_763.clone())) as u64)).wrapping_add(((__nm_btos(t_764.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_763.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_766)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_767 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_763)) as u64), ((__nm_btos(t_764)) as u64));
t_768 = Big::S(14i64);
t_769 = Big::S(4i64);
t_770 = __nm_bofu(((__nm_sblen(&*(t_767.clone()))) as u128));
if (((__nm_blt(t_768.clone(), Big::S(0i64))) | (((__nm_blt(t_769.clone(), Big::S(0i64))) | (((__nm_blt(t_770.clone(), t_768.clone())) | (__nm_blt(__nm_bsub(t_770.clone(), t_768.clone()), t_769.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_771 = (((__nm_btos(t_768.clone())) as u64)).wrapping_add(((__nm_btos(t_769.clone())) as u64));
if ((((((__nm_sbound(&*(t_767.clone()), ((__nm_btos(t_768.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_767.clone()), t_771)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_772 = __nm_sslice(&*(t_767), ((__nm_btos(t_768)) as u64), ((__nm_btos(t_769)) as u64));
t_773 = __nm_cat(&*(t_762), &*(t_772));
t_774 = Big::S(1i64);
t_775 = Big::S(36i64);
t_776 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_774.clone(), Big::S(0i64))) | (((__nm_blt(t_775.clone(), Big::S(0i64))) | (((__nm_blt(t_776.clone(), t_774.clone())) | (__nm_blt(__nm_bsub(t_776.clone(), t_774.clone()), t_775.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_777 = (((__nm_btos(t_774.clone())) as u64)).wrapping_add(((__nm_btos(t_775.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_774.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_777)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_778 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_774)) as u64), ((__nm_btos(t_775)) as u64));
t_779 = Big::S(19i64);
t_780 = Big::S(4i64);
t_781 = __nm_bofu(((__nm_sblen(&*(t_778.clone()))) as u128));
if (((__nm_blt(t_779.clone(), Big::S(0i64))) | (((__nm_blt(t_780.clone(), Big::S(0i64))) | (((__nm_blt(t_781.clone(), t_779.clone())) | (__nm_blt(__nm_bsub(t_781.clone(), t_779.clone()), t_780.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_782 = (((__nm_btos(t_779.clone())) as u64)).wrapping_add(((__nm_btos(t_780.clone())) as u64));
if ((((((__nm_sbound(&*(t_778.clone()), ((__nm_btos(t_779.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_778.clone()), t_782)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_783 = __nm_sslice(&*(t_778), ((__nm_btos(t_779)) as u64), ((__nm_btos(t_780)) as u64));
t_784 = __nm_cat(&*(t_773), &*(t_783));
t_785 = Big::S(1i64);
t_786 = Big::S(36i64);
t_787 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_785.clone(), Big::S(0i64))) | (((__nm_blt(t_786.clone(), Big::S(0i64))) | (((__nm_blt(t_787.clone(), t_785.clone())) | (__nm_blt(__nm_bsub(t_787.clone(), t_785.clone()), t_786.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_788 = (((__nm_btos(t_785.clone())) as u64)).wrapping_add(((__nm_btos(t_786.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_785.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_788)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_789 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_785)) as u64), ((__nm_btos(t_786)) as u64));
t_790 = Big::S(24i64);
t_791 = Big::S(12i64);
t_792 = __nm_bofu(((__nm_sblen(&*(t_789.clone()))) as u128));
if (((__nm_blt(t_790.clone(), Big::S(0i64))) | (((__nm_blt(t_791.clone(), Big::S(0i64))) | (((__nm_blt(t_792.clone(), t_790.clone())) | (__nm_blt(__nm_bsub(t_792.clone(), t_790.clone()), t_791.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_793 = (((__nm_btos(t_790.clone())) as u64)).wrapping_add(((__nm_btos(t_791.clone())) as u64));
if ((((((__nm_sbound(&*(t_789.clone()), ((__nm_btos(t_790.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_789.clone()), t_793)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_794 = __nm_sslice(&*(t_789), ((__nm_btos(t_790)) as u64), ((__nm_btos(t_791)) as u64));
t_795 = __nm_cat(&*(t_784), &*(t_794));
t_796 = k_std_str_lower_ascii_e68674d5(t_795);
t_797 = Big::S(20i64);
t_798 = Big::S(12i64);
t_799 = __nm_bofu(((__nm_sblen(&*(t_796.clone()))) as u128));
if (((__nm_blt(t_797.clone(), Big::S(0i64))) | (((__nm_blt(t_798.clone(), Big::S(0i64))) | (((__nm_blt(t_799.clone(), t_797.clone())) | (__nm_blt(__nm_bsub(t_799.clone(), t_797.clone()), t_798.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_800 = (((__nm_btos(t_797.clone())) as u64)).wrapping_add(((__nm_btos(t_798.clone())) as u64));
if ((((((__nm_sbound(&*(t_796.clone()), ((__nm_btos(t_797.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_796.clone()), t_800)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_801 = __nm_sslice(&*(t_796), ((__nm_btos(t_797)) as u64), ((__nm_btos(t_798)) as u64));
t_802 = __nm_cat(&*(t_741), &*(t_801));
r_803 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_802)) };
} else {
r_803 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_804 = r_803;
} else {
r_804 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_805 = r_804;
} else {
r_805 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1255 = r_805;
} else {
t_806 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
t_807 = Big::S(45i64);
t_808 = __nm_beq(t_806, t_807);
if (t_808) != 0 {
t_809 = Big::S(0i64);
t_810 = Big::S(9i64);
t_811 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_809.clone(), Big::S(0i64))) | (((__nm_blt(t_810.clone(), Big::S(0i64))) | (((__nm_blt(t_811.clone(), t_809.clone())) | (__nm_blt(__nm_bsub(t_811.clone(), t_809.clone()), t_810.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_812 = (((__nm_btos(t_809.clone())) as u64)).wrapping_add(((__nm_btos(t_810.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_809.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_812)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_813 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_809)) as u64), ((__nm_btos(t_810)) as u64));
t_814 = k_std_str_lower_ascii_e68674d5(t_813);
t_815 = __nm_seq(&*(t_814), &*(Arc::<str>::from("urn:uuid:")));
if (t_815) != 0 {
t_816 = Big::S(9i64);
t_817 = Big::S(36i64);
t_818 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_816.clone(), Big::S(0i64))) | (((__nm_blt(t_817.clone(), Big::S(0i64))) | (((__nm_blt(t_818.clone(), t_816.clone())) | (__nm_blt(__nm_bsub(t_818.clone(), t_816.clone()), t_817.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_819 = (((__nm_btos(t_816.clone())) as u64)).wrapping_add(((__nm_btos(t_817.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_816.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_819)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_820 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_816)) as u64), ((__nm_btos(t_817)) as u64));
t_821 = Big::S(8i64);
t_822 = __nm_bofu(((__nm_sblen(&*(t_820.clone()))) as u128));
if (((__nm_blt(t_821.clone(), Big::S(0i64))) | (__nm_ble(t_822, t_821.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_823 = __nm_sbat(&*(t_820), ((__nm_btos(t_821)) as u64));
t_824 = __nm_bofu(((t_823) as u128));
t_825 = Big::S(45i64);
t_826 = __nm_beq(t_824, t_825);
t_827 = Big::S(9i64);
t_828 = Big::S(36i64);
t_829 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_827.clone(), Big::S(0i64))) | (((__nm_blt(t_828.clone(), Big::S(0i64))) | (((__nm_blt(t_829.clone(), t_827.clone())) | (__nm_blt(__nm_bsub(t_829.clone(), t_827.clone()), t_828.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_830 = (((__nm_btos(t_827.clone())) as u64)).wrapping_add(((__nm_btos(t_828.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_827.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_830)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_831 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_827)) as u64), ((__nm_btos(t_828)) as u64));
t_832 = Big::S(13i64);
t_833 = __nm_bofu(((__nm_sblen(&*(t_831.clone()))) as u128));
if (((__nm_blt(t_832.clone(), Big::S(0i64))) | (__nm_ble(t_833, t_832.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_834 = __nm_sbat(&*(t_831), ((__nm_btos(t_832)) as u64));
t_835 = __nm_bofu(((t_834) as u128));
t_836 = Big::S(45i64);
t_837 = __nm_beq(t_835, t_836);
t_838 = ((t_826) & (t_837));
t_839 = Big::S(9i64);
t_840 = Big::S(36i64);
t_841 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_839.clone(), Big::S(0i64))) | (((__nm_blt(t_840.clone(), Big::S(0i64))) | (((__nm_blt(t_841.clone(), t_839.clone())) | (__nm_blt(__nm_bsub(t_841.clone(), t_839.clone()), t_840.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_842 = (((__nm_btos(t_839.clone())) as u64)).wrapping_add(((__nm_btos(t_840.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_839.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_842)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_843 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_839)) as u64), ((__nm_btos(t_840)) as u64));
t_844 = Big::S(18i64);
t_845 = __nm_bofu(((__nm_sblen(&*(t_843.clone()))) as u128));
if (((__nm_blt(t_844.clone(), Big::S(0i64))) | (__nm_ble(t_845, t_844.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_846 = __nm_sbat(&*(t_843), ((__nm_btos(t_844)) as u64));
t_847 = __nm_bofu(((t_846) as u128));
t_848 = Big::S(45i64);
t_849 = __nm_beq(t_847, t_848);
t_850 = ((t_838) & (t_849));
t_851 = Big::S(9i64);
t_852 = Big::S(36i64);
t_853 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_851.clone(), Big::S(0i64))) | (((__nm_blt(t_852.clone(), Big::S(0i64))) | (((__nm_blt(t_853.clone(), t_851.clone())) | (__nm_blt(__nm_bsub(t_853.clone(), t_851.clone()), t_852.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_854 = (((__nm_btos(t_851.clone())) as u64)).wrapping_add(((__nm_btos(t_852.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_851.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_854)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_855 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_851)) as u64), ((__nm_btos(t_852)) as u64));
t_856 = Big::S(23i64);
t_857 = __nm_bofu(((__nm_sblen(&*(t_855.clone()))) as u128));
if (((__nm_blt(t_856.clone(), Big::S(0i64))) | (__nm_ble(t_857, t_856.clone())))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_858 = __nm_sbat(&*(t_855), ((__nm_btos(t_856)) as u64));
t_859 = __nm_bofu(((t_858) as u128));
t_860 = Big::S(45i64);
t_861 = __nm_beq(t_859, t_860);
t_862 = ((t_850) & (t_861));
if (t_862) != 0 {
t_886 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_863(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_887 = Big::S(9i64);
t_888 = Big::S(36i64);
t_889 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_887.clone(), Big::S(0i64))) | (((__nm_blt(t_888.clone(), Big::S(0i64))) | (((__nm_blt(t_889.clone(), t_887.clone())) | (__nm_blt(__nm_bsub(t_889.clone(), t_887.clone()), t_888.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_890 = (((__nm_btos(t_887.clone())) as u64)).wrapping_add(((__nm_btos(t_888.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_887.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_890)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_891 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_887)) as u64), ((__nm_btos(t_888)) as u64));
t_892 = Big::S(0i64);
t_893 = Big::S(8i64);
t_894 = __nm_bofu(((__nm_sblen(&*(t_891.clone()))) as u128));
if (((__nm_blt(t_892.clone(), Big::S(0i64))) | (((__nm_blt(t_893.clone(), Big::S(0i64))) | (((__nm_blt(t_894.clone(), t_892.clone())) | (__nm_blt(__nm_bsub(t_894.clone(), t_892.clone()), t_893.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_895 = (((__nm_btos(t_892.clone())) as u64)).wrapping_add(((__nm_btos(t_893.clone())) as u64));
if ((((((__nm_sbound(&*(t_891.clone()), ((__nm_btos(t_892.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_891.clone()), t_895)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_896 = __nm_sslice(&*(t_891), ((__nm_btos(t_892)) as u64), ((__nm_btos(t_893)) as u64));
t_897 = Big::S(9i64);
t_898 = Big::S(36i64);
t_899 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_897.clone(), Big::S(0i64))) | (((__nm_blt(t_898.clone(), Big::S(0i64))) | (((__nm_blt(t_899.clone(), t_897.clone())) | (__nm_blt(__nm_bsub(t_899.clone(), t_897.clone()), t_898.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_900 = (((__nm_btos(t_897.clone())) as u64)).wrapping_add(((__nm_btos(t_898.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_897.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_900)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_901 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_897)) as u64), ((__nm_btos(t_898)) as u64));
t_902 = Big::S(9i64);
t_903 = Big::S(4i64);
t_904 = __nm_bofu(((__nm_sblen(&*(t_901.clone()))) as u128));
if (((__nm_blt(t_902.clone(), Big::S(0i64))) | (((__nm_blt(t_903.clone(), Big::S(0i64))) | (((__nm_blt(t_904.clone(), t_902.clone())) | (__nm_blt(__nm_bsub(t_904.clone(), t_902.clone()), t_903.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_905 = (((__nm_btos(t_902.clone())) as u64)).wrapping_add(((__nm_btos(t_903.clone())) as u64));
if ((((((__nm_sbound(&*(t_901.clone()), ((__nm_btos(t_902.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_901.clone()), t_905)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_906 = __nm_sslice(&*(t_901), ((__nm_btos(t_902)) as u64), ((__nm_btos(t_903)) as u64));
t_907 = __nm_cat(&*(t_896), &*(t_906));
t_908 = Big::S(9i64);
t_909 = Big::S(36i64);
t_910 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_908.clone(), Big::S(0i64))) | (((__nm_blt(t_909.clone(), Big::S(0i64))) | (((__nm_blt(t_910.clone(), t_908.clone())) | (__nm_blt(__nm_bsub(t_910.clone(), t_908.clone()), t_909.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_911 = (((__nm_btos(t_908.clone())) as u64)).wrapping_add(((__nm_btos(t_909.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_908.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_911)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_912 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_908)) as u64), ((__nm_btos(t_909)) as u64));
t_913 = Big::S(14i64);
t_914 = Big::S(4i64);
t_915 = __nm_bofu(((__nm_sblen(&*(t_912.clone()))) as u128));
if (((__nm_blt(t_913.clone(), Big::S(0i64))) | (((__nm_blt(t_914.clone(), Big::S(0i64))) | (((__nm_blt(t_915.clone(), t_913.clone())) | (__nm_blt(__nm_bsub(t_915.clone(), t_913.clone()), t_914.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_916 = (((__nm_btos(t_913.clone())) as u64)).wrapping_add(((__nm_btos(t_914.clone())) as u64));
if ((((((__nm_sbound(&*(t_912.clone()), ((__nm_btos(t_913.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_912.clone()), t_916)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_917 = __nm_sslice(&*(t_912), ((__nm_btos(t_913)) as u64), ((__nm_btos(t_914)) as u64));
t_918 = __nm_cat(&*(t_907), &*(t_917));
t_919 = Big::S(9i64);
t_920 = Big::S(36i64);
t_921 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_919.clone(), Big::S(0i64))) | (((__nm_blt(t_920.clone(), Big::S(0i64))) | (((__nm_blt(t_921.clone(), t_919.clone())) | (__nm_blt(__nm_bsub(t_921.clone(), t_919.clone()), t_920.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_922 = (((__nm_btos(t_919.clone())) as u64)).wrapping_add(((__nm_btos(t_920.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_919.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_922)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_923 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_919)) as u64), ((__nm_btos(t_920)) as u64));
t_924 = Big::S(19i64);
t_925 = Big::S(4i64);
t_926 = __nm_bofu(((__nm_sblen(&*(t_923.clone()))) as u128));
if (((__nm_blt(t_924.clone(), Big::S(0i64))) | (((__nm_blt(t_925.clone(), Big::S(0i64))) | (((__nm_blt(t_926.clone(), t_924.clone())) | (__nm_blt(__nm_bsub(t_926.clone(), t_924.clone()), t_925.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_927 = (((__nm_btos(t_924.clone())) as u64)).wrapping_add(((__nm_btos(t_925.clone())) as u64));
if ((((((__nm_sbound(&*(t_923.clone()), ((__nm_btos(t_924.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_923.clone()), t_927)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_928 = __nm_sslice(&*(t_923), ((__nm_btos(t_924)) as u64), ((__nm_btos(t_925)) as u64));
t_929 = __nm_cat(&*(t_918), &*(t_928));
t_930 = Big::S(9i64);
t_931 = Big::S(36i64);
t_932 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_930.clone(), Big::S(0i64))) | (((__nm_blt(t_931.clone(), Big::S(0i64))) | (((__nm_blt(t_932.clone(), t_930.clone())) | (__nm_blt(__nm_bsub(t_932.clone(), t_930.clone()), t_931.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_933 = (((__nm_btos(t_930.clone())) as u64)).wrapping_add(((__nm_btos(t_931.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_930.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_933)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_934 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_930)) as u64), ((__nm_btos(t_931)) as u64));
t_935 = Big::S(24i64);
t_936 = Big::S(12i64);
t_937 = __nm_bofu(((__nm_sblen(&*(t_934.clone()))) as u128));
if (((__nm_blt(t_935.clone(), Big::S(0i64))) | (((__nm_blt(t_936.clone(), Big::S(0i64))) | (((__nm_blt(t_937.clone(), t_935.clone())) | (__nm_blt(__nm_bsub(t_937.clone(), t_935.clone()), t_936.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_938 = (((__nm_btos(t_935.clone())) as u64)).wrapping_add(((__nm_btos(t_936.clone())) as u64));
if ((((((__nm_sbound(&*(t_934.clone()), ((__nm_btos(t_935.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_934.clone()), t_938)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_939 = __nm_sslice(&*(t_934), ((__nm_btos(t_935)) as u64), ((__nm_btos(t_936)) as u64));
t_940 = __nm_cat(&*(t_929), &*(t_939));
t_941 = k_std_str_bytes_33c0a508(t_940);
t_942 = k_std_array_all_2c953a97_u(t_886, t_941);
if (t_942) != 0 {
t_943 = Big::S(9i64);
t_944 = Big::S(36i64);
t_945 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_943.clone(), Big::S(0i64))) | (((__nm_blt(t_944.clone(), Big::S(0i64))) | (((__nm_blt(t_945.clone(), t_943.clone())) | (__nm_blt(__nm_bsub(t_945.clone(), t_943.clone()), t_944.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_946 = (((__nm_btos(t_943.clone())) as u64)).wrapping_add(((__nm_btos(t_944.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_943.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_946)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_947 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_943)) as u64), ((__nm_btos(t_944)) as u64));
t_948 = Big::S(0i64);
t_949 = Big::S(8i64);
t_950 = __nm_bofu(((__nm_sblen(&*(t_947.clone()))) as u128));
if (((__nm_blt(t_948.clone(), Big::S(0i64))) | (((__nm_blt(t_949.clone(), Big::S(0i64))) | (((__nm_blt(t_950.clone(), t_948.clone())) | (__nm_blt(__nm_bsub(t_950.clone(), t_948.clone()), t_949.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_951 = (((__nm_btos(t_948.clone())) as u64)).wrapping_add(((__nm_btos(t_949.clone())) as u64));
if ((((((__nm_sbound(&*(t_947.clone()), ((__nm_btos(t_948.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_947.clone()), t_951)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_952 = __nm_sslice(&*(t_947), ((__nm_btos(t_948)) as u64), ((__nm_btos(t_949)) as u64));
t_953 = Big::S(9i64);
t_954 = Big::S(36i64);
t_955 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_953.clone(), Big::S(0i64))) | (((__nm_blt(t_954.clone(), Big::S(0i64))) | (((__nm_blt(t_955.clone(), t_953.clone())) | (__nm_blt(__nm_bsub(t_955.clone(), t_953.clone()), t_954.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_956 = (((__nm_btos(t_953.clone())) as u64)).wrapping_add(((__nm_btos(t_954.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_953.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_956)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_957 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_953)) as u64), ((__nm_btos(t_954)) as u64));
t_958 = Big::S(9i64);
t_959 = Big::S(4i64);
t_960 = __nm_bofu(((__nm_sblen(&*(t_957.clone()))) as u128));
if (((__nm_blt(t_958.clone(), Big::S(0i64))) | (((__nm_blt(t_959.clone(), Big::S(0i64))) | (((__nm_blt(t_960.clone(), t_958.clone())) | (__nm_blt(__nm_bsub(t_960.clone(), t_958.clone()), t_959.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_961 = (((__nm_btos(t_958.clone())) as u64)).wrapping_add(((__nm_btos(t_959.clone())) as u64));
if ((((((__nm_sbound(&*(t_957.clone()), ((__nm_btos(t_958.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_957.clone()), t_961)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_962 = __nm_sslice(&*(t_957), ((__nm_btos(t_958)) as u64), ((__nm_btos(t_959)) as u64));
t_963 = __nm_cat(&*(t_952), &*(t_962));
t_964 = Big::S(9i64);
t_965 = Big::S(36i64);
t_966 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_964.clone(), Big::S(0i64))) | (((__nm_blt(t_965.clone(), Big::S(0i64))) | (((__nm_blt(t_966.clone(), t_964.clone())) | (__nm_blt(__nm_bsub(t_966.clone(), t_964.clone()), t_965.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_967 = (((__nm_btos(t_964.clone())) as u64)).wrapping_add(((__nm_btos(t_965.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_964.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_967)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_968 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_964)) as u64), ((__nm_btos(t_965)) as u64));
t_969 = Big::S(14i64);
t_970 = Big::S(4i64);
t_971 = __nm_bofu(((__nm_sblen(&*(t_968.clone()))) as u128));
if (((__nm_blt(t_969.clone(), Big::S(0i64))) | (((__nm_blt(t_970.clone(), Big::S(0i64))) | (((__nm_blt(t_971.clone(), t_969.clone())) | (__nm_blt(__nm_bsub(t_971.clone(), t_969.clone()), t_970.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_972 = (((__nm_btos(t_969.clone())) as u64)).wrapping_add(((__nm_btos(t_970.clone())) as u64));
if ((((((__nm_sbound(&*(t_968.clone()), ((__nm_btos(t_969.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_968.clone()), t_972)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_973 = __nm_sslice(&*(t_968), ((__nm_btos(t_969)) as u64), ((__nm_btos(t_970)) as u64));
t_974 = __nm_cat(&*(t_963), &*(t_973));
t_975 = Big::S(9i64);
t_976 = Big::S(36i64);
t_977 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_975.clone(), Big::S(0i64))) | (((__nm_blt(t_976.clone(), Big::S(0i64))) | (((__nm_blt(t_977.clone(), t_975.clone())) | (__nm_blt(__nm_bsub(t_977.clone(), t_975.clone()), t_976.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_978 = (((__nm_btos(t_975.clone())) as u64)).wrapping_add(((__nm_btos(t_976.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_975.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_978)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_979 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_975)) as u64), ((__nm_btos(t_976)) as u64));
t_980 = Big::S(19i64);
t_981 = Big::S(4i64);
t_982 = __nm_bofu(((__nm_sblen(&*(t_979.clone()))) as u128));
if (((__nm_blt(t_980.clone(), Big::S(0i64))) | (((__nm_blt(t_981.clone(), Big::S(0i64))) | (((__nm_blt(t_982.clone(), t_980.clone())) | (__nm_blt(__nm_bsub(t_982.clone(), t_980.clone()), t_981.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_983 = (((__nm_btos(t_980.clone())) as u64)).wrapping_add(((__nm_btos(t_981.clone())) as u64));
if ((((((__nm_sbound(&*(t_979.clone()), ((__nm_btos(t_980.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_979.clone()), t_983)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_984 = __nm_sslice(&*(t_979), ((__nm_btos(t_980)) as u64), ((__nm_btos(t_981)) as u64));
t_985 = __nm_cat(&*(t_974), &*(t_984));
t_986 = Big::S(9i64);
t_987 = Big::S(36i64);
t_988 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_986.clone(), Big::S(0i64))) | (((__nm_blt(t_987.clone(), Big::S(0i64))) | (((__nm_blt(t_988.clone(), t_986.clone())) | (__nm_blt(__nm_bsub(t_988.clone(), t_986.clone()), t_987.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_989 = (((__nm_btos(t_986.clone())) as u64)).wrapping_add(((__nm_btos(t_987.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_986.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_989)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_990 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_986)) as u64), ((__nm_btos(t_987)) as u64));
t_991 = Big::S(24i64);
t_992 = Big::S(12i64);
t_993 = __nm_bofu(((__nm_sblen(&*(t_990.clone()))) as u128));
if (((__nm_blt(t_991.clone(), Big::S(0i64))) | (((__nm_blt(t_992.clone(), Big::S(0i64))) | (((__nm_blt(t_993.clone(), t_991.clone())) | (__nm_blt(__nm_bsub(t_993.clone(), t_991.clone()), t_992.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_994 = (((__nm_btos(t_991.clone())) as u64)).wrapping_add(((__nm_btos(t_992.clone())) as u64));
if ((((((__nm_sbound(&*(t_990.clone()), ((__nm_btos(t_991.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_990.clone()), t_994)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_995 = __nm_sslice(&*(t_990), ((__nm_btos(t_991)) as u64), ((__nm_btos(t_992)) as u64));
t_996 = __nm_cat(&*(t_985), &*(t_995));
t_997 = k_std_str_lower_ascii_e68674d5(t_996);
t_998 = Big::S(0i64);
t_999 = Big::S(8i64);
t_1000 = __nm_bofu(((__nm_sblen(&*(t_997.clone()))) as u128));
if (((__nm_blt(t_998.clone(), Big::S(0i64))) | (((__nm_blt(t_999.clone(), Big::S(0i64))) | (((__nm_blt(t_1000.clone(), t_998.clone())) | (__nm_blt(__nm_bsub(t_1000.clone(), t_998.clone()), t_999.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1001 = (((__nm_btos(t_998.clone())) as u64)).wrapping_add(((__nm_btos(t_999.clone())) as u64));
if ((((((__nm_sbound(&*(t_997.clone()), ((__nm_btos(t_998.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_997.clone()), t_1001)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1002 = __nm_sslice(&*(t_997), ((__nm_btos(t_998)) as u64), ((__nm_btos(t_999)) as u64));
t_1003 = __nm_cat(&*(t_1002), &*(Arc::<str>::from("-")));
t_1004 = Big::S(9i64);
t_1005 = Big::S(36i64);
t_1006 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1004.clone(), Big::S(0i64))) | (((__nm_blt(t_1005.clone(), Big::S(0i64))) | (((__nm_blt(t_1006.clone(), t_1004.clone())) | (__nm_blt(__nm_bsub(t_1006.clone(), t_1004.clone()), t_1005.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1007 = (((__nm_btos(t_1004.clone())) as u64)).wrapping_add(((__nm_btos(t_1005.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1004.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1007)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1008 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1004)) as u64), ((__nm_btos(t_1005)) as u64));
t_1009 = Big::S(0i64);
t_1010 = Big::S(8i64);
t_1011 = __nm_bofu(((__nm_sblen(&*(t_1008.clone()))) as u128));
if (((__nm_blt(t_1009.clone(), Big::S(0i64))) | (((__nm_blt(t_1010.clone(), Big::S(0i64))) | (((__nm_blt(t_1011.clone(), t_1009.clone())) | (__nm_blt(__nm_bsub(t_1011.clone(), t_1009.clone()), t_1010.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1012 = (((__nm_btos(t_1009.clone())) as u64)).wrapping_add(((__nm_btos(t_1010.clone())) as u64));
if ((((((__nm_sbound(&*(t_1008.clone()), ((__nm_btos(t_1009.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1008.clone()), t_1012)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1013 = __nm_sslice(&*(t_1008), ((__nm_btos(t_1009)) as u64), ((__nm_btos(t_1010)) as u64));
t_1014 = Big::S(9i64);
t_1015 = Big::S(36i64);
t_1016 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1014.clone(), Big::S(0i64))) | (((__nm_blt(t_1015.clone(), Big::S(0i64))) | (((__nm_blt(t_1016.clone(), t_1014.clone())) | (__nm_blt(__nm_bsub(t_1016.clone(), t_1014.clone()), t_1015.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1017 = (((__nm_btos(t_1014.clone())) as u64)).wrapping_add(((__nm_btos(t_1015.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1014.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1017)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1018 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1014)) as u64), ((__nm_btos(t_1015)) as u64));
t_1019 = Big::S(9i64);
t_1020 = Big::S(4i64);
t_1021 = __nm_bofu(((__nm_sblen(&*(t_1018.clone()))) as u128));
if (((__nm_blt(t_1019.clone(), Big::S(0i64))) | (((__nm_blt(t_1020.clone(), Big::S(0i64))) | (((__nm_blt(t_1021.clone(), t_1019.clone())) | (__nm_blt(__nm_bsub(t_1021.clone(), t_1019.clone()), t_1020.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1022 = (((__nm_btos(t_1019.clone())) as u64)).wrapping_add(((__nm_btos(t_1020.clone())) as u64));
if ((((((__nm_sbound(&*(t_1018.clone()), ((__nm_btos(t_1019.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1018.clone()), t_1022)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1023 = __nm_sslice(&*(t_1018), ((__nm_btos(t_1019)) as u64), ((__nm_btos(t_1020)) as u64));
t_1024 = __nm_cat(&*(t_1013), &*(t_1023));
t_1025 = Big::S(9i64);
t_1026 = Big::S(36i64);
t_1027 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1025.clone(), Big::S(0i64))) | (((__nm_blt(t_1026.clone(), Big::S(0i64))) | (((__nm_blt(t_1027.clone(), t_1025.clone())) | (__nm_blt(__nm_bsub(t_1027.clone(), t_1025.clone()), t_1026.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1028 = (((__nm_btos(t_1025.clone())) as u64)).wrapping_add(((__nm_btos(t_1026.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1025.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1028)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1029 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1025)) as u64), ((__nm_btos(t_1026)) as u64));
t_1030 = Big::S(14i64);
t_1031 = Big::S(4i64);
t_1032 = __nm_bofu(((__nm_sblen(&*(t_1029.clone()))) as u128));
if (((__nm_blt(t_1030.clone(), Big::S(0i64))) | (((__nm_blt(t_1031.clone(), Big::S(0i64))) | (((__nm_blt(t_1032.clone(), t_1030.clone())) | (__nm_blt(__nm_bsub(t_1032.clone(), t_1030.clone()), t_1031.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1033 = (((__nm_btos(t_1030.clone())) as u64)).wrapping_add(((__nm_btos(t_1031.clone())) as u64));
if ((((((__nm_sbound(&*(t_1029.clone()), ((__nm_btos(t_1030.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1029.clone()), t_1033)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1034 = __nm_sslice(&*(t_1029), ((__nm_btos(t_1030)) as u64), ((__nm_btos(t_1031)) as u64));
t_1035 = __nm_cat(&*(t_1024), &*(t_1034));
t_1036 = Big::S(9i64);
t_1037 = Big::S(36i64);
t_1038 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1036.clone(), Big::S(0i64))) | (((__nm_blt(t_1037.clone(), Big::S(0i64))) | (((__nm_blt(t_1038.clone(), t_1036.clone())) | (__nm_blt(__nm_bsub(t_1038.clone(), t_1036.clone()), t_1037.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1039 = (((__nm_btos(t_1036.clone())) as u64)).wrapping_add(((__nm_btos(t_1037.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1036.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1039)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1040 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1036)) as u64), ((__nm_btos(t_1037)) as u64));
t_1041 = Big::S(19i64);
t_1042 = Big::S(4i64);
t_1043 = __nm_bofu(((__nm_sblen(&*(t_1040.clone()))) as u128));
if (((__nm_blt(t_1041.clone(), Big::S(0i64))) | (((__nm_blt(t_1042.clone(), Big::S(0i64))) | (((__nm_blt(t_1043.clone(), t_1041.clone())) | (__nm_blt(__nm_bsub(t_1043.clone(), t_1041.clone()), t_1042.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1044 = (((__nm_btos(t_1041.clone())) as u64)).wrapping_add(((__nm_btos(t_1042.clone())) as u64));
if ((((((__nm_sbound(&*(t_1040.clone()), ((__nm_btos(t_1041.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1040.clone()), t_1044)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1045 = __nm_sslice(&*(t_1040), ((__nm_btos(t_1041)) as u64), ((__nm_btos(t_1042)) as u64));
t_1046 = __nm_cat(&*(t_1035), &*(t_1045));
t_1047 = Big::S(9i64);
t_1048 = Big::S(36i64);
t_1049 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1047.clone(), Big::S(0i64))) | (((__nm_blt(t_1048.clone(), Big::S(0i64))) | (((__nm_blt(t_1049.clone(), t_1047.clone())) | (__nm_blt(__nm_bsub(t_1049.clone(), t_1047.clone()), t_1048.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1050 = (((__nm_btos(t_1047.clone())) as u64)).wrapping_add(((__nm_btos(t_1048.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1047.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1050)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1051 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1047)) as u64), ((__nm_btos(t_1048)) as u64));
t_1052 = Big::S(24i64);
t_1053 = Big::S(12i64);
t_1054 = __nm_bofu(((__nm_sblen(&*(t_1051.clone()))) as u128));
if (((__nm_blt(t_1052.clone(), Big::S(0i64))) | (((__nm_blt(t_1053.clone(), Big::S(0i64))) | (((__nm_blt(t_1054.clone(), t_1052.clone())) | (__nm_blt(__nm_bsub(t_1054.clone(), t_1052.clone()), t_1053.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1055 = (((__nm_btos(t_1052.clone())) as u64)).wrapping_add(((__nm_btos(t_1053.clone())) as u64));
if ((((((__nm_sbound(&*(t_1051.clone()), ((__nm_btos(t_1052.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1051.clone()), t_1055)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1056 = __nm_sslice(&*(t_1051), ((__nm_btos(t_1052)) as u64), ((__nm_btos(t_1053)) as u64));
t_1057 = __nm_cat(&*(t_1046), &*(t_1056));
t_1058 = k_std_str_lower_ascii_e68674d5(t_1057);
t_1059 = Big::S(8i64);
t_1060 = Big::S(4i64);
t_1061 = __nm_bofu(((__nm_sblen(&*(t_1058.clone()))) as u128));
if (((__nm_blt(t_1059.clone(), Big::S(0i64))) | (((__nm_blt(t_1060.clone(), Big::S(0i64))) | (((__nm_blt(t_1061.clone(), t_1059.clone())) | (__nm_blt(__nm_bsub(t_1061.clone(), t_1059.clone()), t_1060.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1062 = (((__nm_btos(t_1059.clone())) as u64)).wrapping_add(((__nm_btos(t_1060.clone())) as u64));
if ((((((__nm_sbound(&*(t_1058.clone()), ((__nm_btos(t_1059.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1058.clone()), t_1062)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1063 = __nm_sslice(&*(t_1058), ((__nm_btos(t_1059)) as u64), ((__nm_btos(t_1060)) as u64));
t_1064 = __nm_cat(&*(t_1003), &*(t_1063));
t_1065 = __nm_cat(&*(t_1064), &*(Arc::<str>::from("-")));
t_1066 = Big::S(9i64);
t_1067 = Big::S(36i64);
t_1068 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1066.clone(), Big::S(0i64))) | (((__nm_blt(t_1067.clone(), Big::S(0i64))) | (((__nm_blt(t_1068.clone(), t_1066.clone())) | (__nm_blt(__nm_bsub(t_1068.clone(), t_1066.clone()), t_1067.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1069 = (((__nm_btos(t_1066.clone())) as u64)).wrapping_add(((__nm_btos(t_1067.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1066.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1069)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1070 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1066)) as u64), ((__nm_btos(t_1067)) as u64));
t_1071 = Big::S(0i64);
t_1072 = Big::S(8i64);
t_1073 = __nm_bofu(((__nm_sblen(&*(t_1070.clone()))) as u128));
if (((__nm_blt(t_1071.clone(), Big::S(0i64))) | (((__nm_blt(t_1072.clone(), Big::S(0i64))) | (((__nm_blt(t_1073.clone(), t_1071.clone())) | (__nm_blt(__nm_bsub(t_1073.clone(), t_1071.clone()), t_1072.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1074 = (((__nm_btos(t_1071.clone())) as u64)).wrapping_add(((__nm_btos(t_1072.clone())) as u64));
if ((((((__nm_sbound(&*(t_1070.clone()), ((__nm_btos(t_1071.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1070.clone()), t_1074)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1075 = __nm_sslice(&*(t_1070), ((__nm_btos(t_1071)) as u64), ((__nm_btos(t_1072)) as u64));
t_1076 = Big::S(9i64);
t_1077 = Big::S(36i64);
t_1078 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1076.clone(), Big::S(0i64))) | (((__nm_blt(t_1077.clone(), Big::S(0i64))) | (((__nm_blt(t_1078.clone(), t_1076.clone())) | (__nm_blt(__nm_bsub(t_1078.clone(), t_1076.clone()), t_1077.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1079 = (((__nm_btos(t_1076.clone())) as u64)).wrapping_add(((__nm_btos(t_1077.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1076.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1079)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1080 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1076)) as u64), ((__nm_btos(t_1077)) as u64));
t_1081 = Big::S(9i64);
t_1082 = Big::S(4i64);
t_1083 = __nm_bofu(((__nm_sblen(&*(t_1080.clone()))) as u128));
if (((__nm_blt(t_1081.clone(), Big::S(0i64))) | (((__nm_blt(t_1082.clone(), Big::S(0i64))) | (((__nm_blt(t_1083.clone(), t_1081.clone())) | (__nm_blt(__nm_bsub(t_1083.clone(), t_1081.clone()), t_1082.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1084 = (((__nm_btos(t_1081.clone())) as u64)).wrapping_add(((__nm_btos(t_1082.clone())) as u64));
if ((((((__nm_sbound(&*(t_1080.clone()), ((__nm_btos(t_1081.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1080.clone()), t_1084)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1085 = __nm_sslice(&*(t_1080), ((__nm_btos(t_1081)) as u64), ((__nm_btos(t_1082)) as u64));
t_1086 = __nm_cat(&*(t_1075), &*(t_1085));
t_1087 = Big::S(9i64);
t_1088 = Big::S(36i64);
t_1089 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1087.clone(), Big::S(0i64))) | (((__nm_blt(t_1088.clone(), Big::S(0i64))) | (((__nm_blt(t_1089.clone(), t_1087.clone())) | (__nm_blt(__nm_bsub(t_1089.clone(), t_1087.clone()), t_1088.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1090 = (((__nm_btos(t_1087.clone())) as u64)).wrapping_add(((__nm_btos(t_1088.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1087.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1090)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1091 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1087)) as u64), ((__nm_btos(t_1088)) as u64));
t_1092 = Big::S(14i64);
t_1093 = Big::S(4i64);
t_1094 = __nm_bofu(((__nm_sblen(&*(t_1091.clone()))) as u128));
if (((__nm_blt(t_1092.clone(), Big::S(0i64))) | (((__nm_blt(t_1093.clone(), Big::S(0i64))) | (((__nm_blt(t_1094.clone(), t_1092.clone())) | (__nm_blt(__nm_bsub(t_1094.clone(), t_1092.clone()), t_1093.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1095 = (((__nm_btos(t_1092.clone())) as u64)).wrapping_add(((__nm_btos(t_1093.clone())) as u64));
if ((((((__nm_sbound(&*(t_1091.clone()), ((__nm_btos(t_1092.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1091.clone()), t_1095)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1096 = __nm_sslice(&*(t_1091), ((__nm_btos(t_1092)) as u64), ((__nm_btos(t_1093)) as u64));
t_1097 = __nm_cat(&*(t_1086), &*(t_1096));
t_1098 = Big::S(9i64);
t_1099 = Big::S(36i64);
t_1100 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1098.clone(), Big::S(0i64))) | (((__nm_blt(t_1099.clone(), Big::S(0i64))) | (((__nm_blt(t_1100.clone(), t_1098.clone())) | (__nm_blt(__nm_bsub(t_1100.clone(), t_1098.clone()), t_1099.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1101 = (((__nm_btos(t_1098.clone())) as u64)).wrapping_add(((__nm_btos(t_1099.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1098.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1101)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1102 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1098)) as u64), ((__nm_btos(t_1099)) as u64));
t_1103 = Big::S(19i64);
t_1104 = Big::S(4i64);
t_1105 = __nm_bofu(((__nm_sblen(&*(t_1102.clone()))) as u128));
if (((__nm_blt(t_1103.clone(), Big::S(0i64))) | (((__nm_blt(t_1104.clone(), Big::S(0i64))) | (((__nm_blt(t_1105.clone(), t_1103.clone())) | (__nm_blt(__nm_bsub(t_1105.clone(), t_1103.clone()), t_1104.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1106 = (((__nm_btos(t_1103.clone())) as u64)).wrapping_add(((__nm_btos(t_1104.clone())) as u64));
if ((((((__nm_sbound(&*(t_1102.clone()), ((__nm_btos(t_1103.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1102.clone()), t_1106)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1107 = __nm_sslice(&*(t_1102), ((__nm_btos(t_1103)) as u64), ((__nm_btos(t_1104)) as u64));
t_1108 = __nm_cat(&*(t_1097), &*(t_1107));
t_1109 = Big::S(9i64);
t_1110 = Big::S(36i64);
t_1111 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1109.clone(), Big::S(0i64))) | (((__nm_blt(t_1110.clone(), Big::S(0i64))) | (((__nm_blt(t_1111.clone(), t_1109.clone())) | (__nm_blt(__nm_bsub(t_1111.clone(), t_1109.clone()), t_1110.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1112 = (((__nm_btos(t_1109.clone())) as u64)).wrapping_add(((__nm_btos(t_1110.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1109.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1112)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1113 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1109)) as u64), ((__nm_btos(t_1110)) as u64));
t_1114 = Big::S(24i64);
t_1115 = Big::S(12i64);
t_1116 = __nm_bofu(((__nm_sblen(&*(t_1113.clone()))) as u128));
if (((__nm_blt(t_1114.clone(), Big::S(0i64))) | (((__nm_blt(t_1115.clone(), Big::S(0i64))) | (((__nm_blt(t_1116.clone(), t_1114.clone())) | (__nm_blt(__nm_bsub(t_1116.clone(), t_1114.clone()), t_1115.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1117 = (((__nm_btos(t_1114.clone())) as u64)).wrapping_add(((__nm_btos(t_1115.clone())) as u64));
if ((((((__nm_sbound(&*(t_1113.clone()), ((__nm_btos(t_1114.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1113.clone()), t_1117)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1118 = __nm_sslice(&*(t_1113), ((__nm_btos(t_1114)) as u64), ((__nm_btos(t_1115)) as u64));
t_1119 = __nm_cat(&*(t_1108), &*(t_1118));
t_1120 = k_std_str_lower_ascii_e68674d5(t_1119);
t_1121 = Big::S(12i64);
t_1122 = Big::S(4i64);
t_1123 = __nm_bofu(((__nm_sblen(&*(t_1120.clone()))) as u128));
if (((__nm_blt(t_1121.clone(), Big::S(0i64))) | (((__nm_blt(t_1122.clone(), Big::S(0i64))) | (((__nm_blt(t_1123.clone(), t_1121.clone())) | (__nm_blt(__nm_bsub(t_1123.clone(), t_1121.clone()), t_1122.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1124 = (((__nm_btos(t_1121.clone())) as u64)).wrapping_add(((__nm_btos(t_1122.clone())) as u64));
if ((((((__nm_sbound(&*(t_1120.clone()), ((__nm_btos(t_1121.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1120.clone()), t_1124)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1125 = __nm_sslice(&*(t_1120), ((__nm_btos(t_1121)) as u64), ((__nm_btos(t_1122)) as u64));
t_1126 = __nm_cat(&*(t_1065), &*(t_1125));
t_1127 = __nm_cat(&*(t_1126), &*(Arc::<str>::from("-")));
t_1128 = Big::S(9i64);
t_1129 = Big::S(36i64);
t_1130 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1128.clone(), Big::S(0i64))) | (((__nm_blt(t_1129.clone(), Big::S(0i64))) | (((__nm_blt(t_1130.clone(), t_1128.clone())) | (__nm_blt(__nm_bsub(t_1130.clone(), t_1128.clone()), t_1129.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1131 = (((__nm_btos(t_1128.clone())) as u64)).wrapping_add(((__nm_btos(t_1129.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1128.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1131)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1132 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1128)) as u64), ((__nm_btos(t_1129)) as u64));
t_1133 = Big::S(0i64);
t_1134 = Big::S(8i64);
t_1135 = __nm_bofu(((__nm_sblen(&*(t_1132.clone()))) as u128));
if (((__nm_blt(t_1133.clone(), Big::S(0i64))) | (((__nm_blt(t_1134.clone(), Big::S(0i64))) | (((__nm_blt(t_1135.clone(), t_1133.clone())) | (__nm_blt(__nm_bsub(t_1135.clone(), t_1133.clone()), t_1134.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1136 = (((__nm_btos(t_1133.clone())) as u64)).wrapping_add(((__nm_btos(t_1134.clone())) as u64));
if ((((((__nm_sbound(&*(t_1132.clone()), ((__nm_btos(t_1133.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1132.clone()), t_1136)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1137 = __nm_sslice(&*(t_1132), ((__nm_btos(t_1133)) as u64), ((__nm_btos(t_1134)) as u64));
t_1138 = Big::S(9i64);
t_1139 = Big::S(36i64);
t_1140 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1138.clone(), Big::S(0i64))) | (((__nm_blt(t_1139.clone(), Big::S(0i64))) | (((__nm_blt(t_1140.clone(), t_1138.clone())) | (__nm_blt(__nm_bsub(t_1140.clone(), t_1138.clone()), t_1139.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1141 = (((__nm_btos(t_1138.clone())) as u64)).wrapping_add(((__nm_btos(t_1139.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1138.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1141)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1142 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1138)) as u64), ((__nm_btos(t_1139)) as u64));
t_1143 = Big::S(9i64);
t_1144 = Big::S(4i64);
t_1145 = __nm_bofu(((__nm_sblen(&*(t_1142.clone()))) as u128));
if (((__nm_blt(t_1143.clone(), Big::S(0i64))) | (((__nm_blt(t_1144.clone(), Big::S(0i64))) | (((__nm_blt(t_1145.clone(), t_1143.clone())) | (__nm_blt(__nm_bsub(t_1145.clone(), t_1143.clone()), t_1144.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1146 = (((__nm_btos(t_1143.clone())) as u64)).wrapping_add(((__nm_btos(t_1144.clone())) as u64));
if ((((((__nm_sbound(&*(t_1142.clone()), ((__nm_btos(t_1143.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1142.clone()), t_1146)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1147 = __nm_sslice(&*(t_1142), ((__nm_btos(t_1143)) as u64), ((__nm_btos(t_1144)) as u64));
t_1148 = __nm_cat(&*(t_1137), &*(t_1147));
t_1149 = Big::S(9i64);
t_1150 = Big::S(36i64);
t_1151 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1149.clone(), Big::S(0i64))) | (((__nm_blt(t_1150.clone(), Big::S(0i64))) | (((__nm_blt(t_1151.clone(), t_1149.clone())) | (__nm_blt(__nm_bsub(t_1151.clone(), t_1149.clone()), t_1150.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1152 = (((__nm_btos(t_1149.clone())) as u64)).wrapping_add(((__nm_btos(t_1150.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1149.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1152)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1153 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1149)) as u64), ((__nm_btos(t_1150)) as u64));
t_1154 = Big::S(14i64);
t_1155 = Big::S(4i64);
t_1156 = __nm_bofu(((__nm_sblen(&*(t_1153.clone()))) as u128));
if (((__nm_blt(t_1154.clone(), Big::S(0i64))) | (((__nm_blt(t_1155.clone(), Big::S(0i64))) | (((__nm_blt(t_1156.clone(), t_1154.clone())) | (__nm_blt(__nm_bsub(t_1156.clone(), t_1154.clone()), t_1155.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1157 = (((__nm_btos(t_1154.clone())) as u64)).wrapping_add(((__nm_btos(t_1155.clone())) as u64));
if ((((((__nm_sbound(&*(t_1153.clone()), ((__nm_btos(t_1154.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1153.clone()), t_1157)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1158 = __nm_sslice(&*(t_1153), ((__nm_btos(t_1154)) as u64), ((__nm_btos(t_1155)) as u64));
t_1159 = __nm_cat(&*(t_1148), &*(t_1158));
t_1160 = Big::S(9i64);
t_1161 = Big::S(36i64);
t_1162 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1160.clone(), Big::S(0i64))) | (((__nm_blt(t_1161.clone(), Big::S(0i64))) | (((__nm_blt(t_1162.clone(), t_1160.clone())) | (__nm_blt(__nm_bsub(t_1162.clone(), t_1160.clone()), t_1161.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1163 = (((__nm_btos(t_1160.clone())) as u64)).wrapping_add(((__nm_btos(t_1161.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1160.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1163)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1164 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1160)) as u64), ((__nm_btos(t_1161)) as u64));
t_1165 = Big::S(19i64);
t_1166 = Big::S(4i64);
t_1167 = __nm_bofu(((__nm_sblen(&*(t_1164.clone()))) as u128));
if (((__nm_blt(t_1165.clone(), Big::S(0i64))) | (((__nm_blt(t_1166.clone(), Big::S(0i64))) | (((__nm_blt(t_1167.clone(), t_1165.clone())) | (__nm_blt(__nm_bsub(t_1167.clone(), t_1165.clone()), t_1166.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1168 = (((__nm_btos(t_1165.clone())) as u64)).wrapping_add(((__nm_btos(t_1166.clone())) as u64));
if ((((((__nm_sbound(&*(t_1164.clone()), ((__nm_btos(t_1165.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1164.clone()), t_1168)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1169 = __nm_sslice(&*(t_1164), ((__nm_btos(t_1165)) as u64), ((__nm_btos(t_1166)) as u64));
t_1170 = __nm_cat(&*(t_1159), &*(t_1169));
t_1171 = Big::S(9i64);
t_1172 = Big::S(36i64);
t_1173 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1171.clone(), Big::S(0i64))) | (((__nm_blt(t_1172.clone(), Big::S(0i64))) | (((__nm_blt(t_1173.clone(), t_1171.clone())) | (__nm_blt(__nm_bsub(t_1173.clone(), t_1171.clone()), t_1172.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1174 = (((__nm_btos(t_1171.clone())) as u64)).wrapping_add(((__nm_btos(t_1172.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1171.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1174)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1175 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1171)) as u64), ((__nm_btos(t_1172)) as u64));
t_1176 = Big::S(24i64);
t_1177 = Big::S(12i64);
t_1178 = __nm_bofu(((__nm_sblen(&*(t_1175.clone()))) as u128));
if (((__nm_blt(t_1176.clone(), Big::S(0i64))) | (((__nm_blt(t_1177.clone(), Big::S(0i64))) | (((__nm_blt(t_1178.clone(), t_1176.clone())) | (__nm_blt(__nm_bsub(t_1178.clone(), t_1176.clone()), t_1177.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1179 = (((__nm_btos(t_1176.clone())) as u64)).wrapping_add(((__nm_btos(t_1177.clone())) as u64));
if ((((((__nm_sbound(&*(t_1175.clone()), ((__nm_btos(t_1176.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1175.clone()), t_1179)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1180 = __nm_sslice(&*(t_1175), ((__nm_btos(t_1176)) as u64), ((__nm_btos(t_1177)) as u64));
t_1181 = __nm_cat(&*(t_1170), &*(t_1180));
t_1182 = k_std_str_lower_ascii_e68674d5(t_1181);
t_1183 = Big::S(16i64);
t_1184 = Big::S(4i64);
t_1185 = __nm_bofu(((__nm_sblen(&*(t_1182.clone()))) as u128));
if (((__nm_blt(t_1183.clone(), Big::S(0i64))) | (((__nm_blt(t_1184.clone(), Big::S(0i64))) | (((__nm_blt(t_1185.clone(), t_1183.clone())) | (__nm_blt(__nm_bsub(t_1185.clone(), t_1183.clone()), t_1184.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1186 = (((__nm_btos(t_1183.clone())) as u64)).wrapping_add(((__nm_btos(t_1184.clone())) as u64));
if ((((((__nm_sbound(&*(t_1182.clone()), ((__nm_btos(t_1183.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1182.clone()), t_1186)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1187 = __nm_sslice(&*(t_1182), ((__nm_btos(t_1183)) as u64), ((__nm_btos(t_1184)) as u64));
t_1188 = __nm_cat(&*(t_1127), &*(t_1187));
t_1189 = __nm_cat(&*(t_1188), &*(Arc::<str>::from("-")));
t_1190 = Big::S(9i64);
t_1191 = Big::S(36i64);
t_1192 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1190.clone(), Big::S(0i64))) | (((__nm_blt(t_1191.clone(), Big::S(0i64))) | (((__nm_blt(t_1192.clone(), t_1190.clone())) | (__nm_blt(__nm_bsub(t_1192.clone(), t_1190.clone()), t_1191.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1193 = (((__nm_btos(t_1190.clone())) as u64)).wrapping_add(((__nm_btos(t_1191.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1190.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1193)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1194 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1190)) as u64), ((__nm_btos(t_1191)) as u64));
t_1195 = Big::S(0i64);
t_1196 = Big::S(8i64);
t_1197 = __nm_bofu(((__nm_sblen(&*(t_1194.clone()))) as u128));
if (((__nm_blt(t_1195.clone(), Big::S(0i64))) | (((__nm_blt(t_1196.clone(), Big::S(0i64))) | (((__nm_blt(t_1197.clone(), t_1195.clone())) | (__nm_blt(__nm_bsub(t_1197.clone(), t_1195.clone()), t_1196.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1198 = (((__nm_btos(t_1195.clone())) as u64)).wrapping_add(((__nm_btos(t_1196.clone())) as u64));
if ((((((__nm_sbound(&*(t_1194.clone()), ((__nm_btos(t_1195.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1194.clone()), t_1198)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1199 = __nm_sslice(&*(t_1194), ((__nm_btos(t_1195)) as u64), ((__nm_btos(t_1196)) as u64));
t_1200 = Big::S(9i64);
t_1201 = Big::S(36i64);
t_1202 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1200.clone(), Big::S(0i64))) | (((__nm_blt(t_1201.clone(), Big::S(0i64))) | (((__nm_blt(t_1202.clone(), t_1200.clone())) | (__nm_blt(__nm_bsub(t_1202.clone(), t_1200.clone()), t_1201.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1203 = (((__nm_btos(t_1200.clone())) as u64)).wrapping_add(((__nm_btos(t_1201.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1200.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1203)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1204 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1200)) as u64), ((__nm_btos(t_1201)) as u64));
t_1205 = Big::S(9i64);
t_1206 = Big::S(4i64);
t_1207 = __nm_bofu(((__nm_sblen(&*(t_1204.clone()))) as u128));
if (((__nm_blt(t_1205.clone(), Big::S(0i64))) | (((__nm_blt(t_1206.clone(), Big::S(0i64))) | (((__nm_blt(t_1207.clone(), t_1205.clone())) | (__nm_blt(__nm_bsub(t_1207.clone(), t_1205.clone()), t_1206.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1208 = (((__nm_btos(t_1205.clone())) as u64)).wrapping_add(((__nm_btos(t_1206.clone())) as u64));
if ((((((__nm_sbound(&*(t_1204.clone()), ((__nm_btos(t_1205.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1204.clone()), t_1208)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1209 = __nm_sslice(&*(t_1204), ((__nm_btos(t_1205)) as u64), ((__nm_btos(t_1206)) as u64));
t_1210 = __nm_cat(&*(t_1199), &*(t_1209));
t_1211 = Big::S(9i64);
t_1212 = Big::S(36i64);
t_1213 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1211.clone(), Big::S(0i64))) | (((__nm_blt(t_1212.clone(), Big::S(0i64))) | (((__nm_blt(t_1213.clone(), t_1211.clone())) | (__nm_blt(__nm_bsub(t_1213.clone(), t_1211.clone()), t_1212.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1214 = (((__nm_btos(t_1211.clone())) as u64)).wrapping_add(((__nm_btos(t_1212.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1211.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1214)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1215 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1211)) as u64), ((__nm_btos(t_1212)) as u64));
t_1216 = Big::S(14i64);
t_1217 = Big::S(4i64);
t_1218 = __nm_bofu(((__nm_sblen(&*(t_1215.clone()))) as u128));
if (((__nm_blt(t_1216.clone(), Big::S(0i64))) | (((__nm_blt(t_1217.clone(), Big::S(0i64))) | (((__nm_blt(t_1218.clone(), t_1216.clone())) | (__nm_blt(__nm_bsub(t_1218.clone(), t_1216.clone()), t_1217.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1219 = (((__nm_btos(t_1216.clone())) as u64)).wrapping_add(((__nm_btos(t_1217.clone())) as u64));
if ((((((__nm_sbound(&*(t_1215.clone()), ((__nm_btos(t_1216.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1215.clone()), t_1219)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1220 = __nm_sslice(&*(t_1215), ((__nm_btos(t_1216)) as u64), ((__nm_btos(t_1217)) as u64));
t_1221 = __nm_cat(&*(t_1210), &*(t_1220));
t_1222 = Big::S(9i64);
t_1223 = Big::S(36i64);
t_1224 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1222.clone(), Big::S(0i64))) | (((__nm_blt(t_1223.clone(), Big::S(0i64))) | (((__nm_blt(t_1224.clone(), t_1222.clone())) | (__nm_blt(__nm_bsub(t_1224.clone(), t_1222.clone()), t_1223.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1225 = (((__nm_btos(t_1222.clone())) as u64)).wrapping_add(((__nm_btos(t_1223.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1222.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1225)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1226 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1222)) as u64), ((__nm_btos(t_1223)) as u64));
t_1227 = Big::S(19i64);
t_1228 = Big::S(4i64);
t_1229 = __nm_bofu(((__nm_sblen(&*(t_1226.clone()))) as u128));
if (((__nm_blt(t_1227.clone(), Big::S(0i64))) | (((__nm_blt(t_1228.clone(), Big::S(0i64))) | (((__nm_blt(t_1229.clone(), t_1227.clone())) | (__nm_blt(__nm_bsub(t_1229.clone(), t_1227.clone()), t_1228.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1230 = (((__nm_btos(t_1227.clone())) as u64)).wrapping_add(((__nm_btos(t_1228.clone())) as u64));
if ((((((__nm_sbound(&*(t_1226.clone()), ((__nm_btos(t_1227.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1226.clone()), t_1230)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1231 = __nm_sslice(&*(t_1226), ((__nm_btos(t_1227)) as u64), ((__nm_btos(t_1228)) as u64));
t_1232 = __nm_cat(&*(t_1221), &*(t_1231));
t_1233 = Big::S(9i64);
t_1234 = Big::S(36i64);
t_1235 = __nm_bofu(((__nm_sblen(&*(t_8.clone()))) as u128));
if (((__nm_blt(t_1233.clone(), Big::S(0i64))) | (((__nm_blt(t_1234.clone(), Big::S(0i64))) | (((__nm_blt(t_1235.clone(), t_1233.clone())) | (__nm_blt(__nm_bsub(t_1235.clone(), t_1233.clone()), t_1234.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1236 = (((__nm_btos(t_1233.clone())) as u64)).wrapping_add(((__nm_btos(t_1234.clone())) as u64));
if ((((((__nm_sbound(&*(t_8.clone()), ((__nm_btos(t_1233.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_8.clone()), t_1236)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1237 = __nm_sslice(&*(t_8.clone()), ((__nm_btos(t_1233)) as u64), ((__nm_btos(t_1234)) as u64));
t_1238 = Big::S(24i64);
t_1239 = Big::S(12i64);
t_1240 = __nm_bofu(((__nm_sblen(&*(t_1237.clone()))) as u128));
if (((__nm_blt(t_1238.clone(), Big::S(0i64))) | (((__nm_blt(t_1239.clone(), Big::S(0i64))) | (((__nm_blt(t_1240.clone(), t_1238.clone())) | (__nm_blt(__nm_bsub(t_1240.clone(), t_1238.clone()), t_1239.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1241 = (((__nm_btos(t_1238.clone())) as u64)).wrapping_add(((__nm_btos(t_1239.clone())) as u64));
if ((((((__nm_sbound(&*(t_1237.clone()), ((__nm_btos(t_1238.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1237.clone()), t_1241)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1242 = __nm_sslice(&*(t_1237), ((__nm_btos(t_1238)) as u64), ((__nm_btos(t_1239)) as u64));
t_1243 = __nm_cat(&*(t_1232), &*(t_1242));
t_1244 = k_std_str_lower_ascii_e68674d5(t_1243);
t_1245 = Big::S(20i64);
t_1246 = Big::S(12i64);
t_1247 = __nm_bofu(((__nm_sblen(&*(t_1244.clone()))) as u128));
if (((__nm_blt(t_1245.clone(), Big::S(0i64))) | (((__nm_blt(t_1246.clone(), Big::S(0i64))) | (((__nm_blt(t_1247.clone(), t_1245.clone())) | (__nm_blt(__nm_bsub(t_1247.clone(), t_1245.clone()), t_1246.clone())))))))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_1248 = (((__nm_btos(t_1245.clone())) as u64)).wrapping_add(((__nm_btos(t_1246.clone())) as u64));
if ((((((__nm_sbound(&*(t_1244.clone()), ((__nm_btos(t_1245.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_1244.clone()), t_1248)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.subscribe.Selector.from_request", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_1249 = __nm_sslice(&*(t_1244), ((__nm_btos(t_1245)) as u64), ((__nm_btos(t_1246)) as u64));
t_1250 = __nm_cat(&*(t_1189), &*(t_1249));
r_1251 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1250)) };
} else {
r_1251 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1252 = r_1251;
} else {
r_1252 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1253 = r_1252;
} else {
r_1253 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1254 = r_1253;
} else {
r_1254 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_1255 = r_1254;
}
r_1256 = r_1255;
}
r_1257 = r_1256;
}
r_1258 = r_1257;
} else {
r_1258 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
{ let __nm_s = r_1258;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_1259 = k_strata_kernel_debug_str_366768f8(t_8);
t_1260 = __nm_cat(&*(t_1259), &*(Arc::<str>::from(" is not a segment id")));
r_1264 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C1(t_1260)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1261 = __f0.clone();
t_1262 = Tstrata_types_Uuid { f_0: v_1261 };
t_1263 = Tstrata_types_SegmentId { f_0: t_1262 };
r_1264 = Tstrata_types_Result_d3421c51 { v: Arc::new(__nm_Tstrata_types_Result_d3421c51::C0(t_1263)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1264;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d3421c51::C0(__f0) => {
v_1265 = __f0.clone();
t_1266 = { let mut __t = v_12; let __v = v_1265; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1268 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C0(t_1266)) };
}
__nm_Tstrata_types_Result_d3421c51::C1(__f0) => {
v_1267 = __f0.clone();
r_1268 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1267)) };
}
_ => {
__nm_trap();
}
}
}
r_1270 = r_1268;
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
v_1269 = __f0.clone();
r_1270 = Tstrata_types_Result_78445723 { v: Arc::new(__nm_Tstrata_types_Result_78445723::C1(v_1269)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_1270;
t_9 = (t_9).wrapping_add(1u64);
}
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_78445723::C0(__f0) => {
v_1271 = __f0.clone();
t_1272 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_1273 = k_std_set_of_array_5d69e94c_u(t_1272, v_1271);
t_1274 = k_std_set_elements_401a9c15(t_1273);
t_1275 = Tstd_Option_349df6dc { v: Arc::new(__nm_Tstd_Option_349df6dc::C1(t_1274)) };
r_1277 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C0(t_1275)) };
}
__nm_Tstrata_types_Result_78445723::C1(__f0) => {
v_1276 = __f0.clone();
r_1277 = Tstrata_types_Result_31c6ac90 { v: Arc::new(__nm_Tstrata_types_Result_31c6ac90::C1(v_1276)) };
}
_ => {
__nm_trap();
}
}
}
r_1278 = r_1277;
}
r_1279 = r_1278;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1279;
match &*__nm_s.v {
__nm_Tstrata_types_Result_31c6ac90::C0(__f0) => {
v_1280 = __f0.clone();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_1281 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C0) };
r_1313 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_1281)) };
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1282 = __f0.clone();
t_1283 = __nm_bofu((((v_1282.len() as u64)) as u128));
t_1284 = Big::S(0i64);
t_1285 = __nm_beq(t_1283, t_1284);
if (t_1285) != 0 {
r_1312 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(Arc::<str>::from("units names no unit, so it would match nothing"))) };
} else {
t_1286 = Arc::new(Vec::<Tstrata_types_LedgerUnit>::new());
t_1287 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_1286)) };
t_1288 = t_1287;
t_1290 = 0u64;
t_1291 = (v_1282.len() as u64);
'l_L_1292: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1290) >= (t_1291)) as u8)) != 0 {
break 'l_L_1292;
} else {
}
t_1289 = v_1282[__nm_ix(t_1290)].clone();
{ let __nm_s = t_1288;
match &*__nm_s.v {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
v_1293 = __f0.clone();
t_1294 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(t_1289);
{ let __nm_s = t_1294;
match &*__nm_s.v {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
v_1295 = __f0.clone();
r_1298 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C0(v_1295)) };
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
v_1296 = __f0.clone();
t_1297 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1296);
r_1298 = Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(t_1297)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1298;
match &*__nm_s.v {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
v_1299 = __f0.clone();
t_1300 = { let mut __t = v_1293; let __v = v_1299; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1302 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C0(t_1300)) };
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
v_1301 = __f0.clone();
r_1302 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1301)) };
}
_ => {
__nm_trap();
}
}
}
r_1304 = r_1302;
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
v_1303 = __f0.clone();
r_1304 = Tstrata_types_Result_eb948ebf { v: Arc::new(__nm_Tstrata_types_Result_eb948ebf::C1(v_1303)) };
}
_ => {
__nm_trap();
}
}
}
t_1288 = r_1304;
t_1290 = (t_1290).wrapping_add(1u64);
}
{ let __nm_s = t_1288;
match &*__nm_s.v {
__nm_Tstrata_types_Result_eb948ebf::C0(__f0) => {
v_1305 = __f0.clone();
t_1306 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_1307 = k_std_set_of_array_e20b57f9_u(t_1306, v_1305);
t_1308 = k_std_set_elements_107799d0(t_1307);
t_1309 = Tstd_Option_e11fcfff { v: Arc::new(__nm_Tstd_Option_e11fcfff::C1(t_1308)) };
r_1311 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C0(t_1309)) };
}
__nm_Tstrata_types_Result_eb948ebf::C1(__f0) => {
v_1310 = __f0.clone();
r_1311 = Tstrata_types_Result_35f0b83f { v: Arc::new(__nm_Tstrata_types_Result_35f0b83f::C1(v_1310)) };
}
_ => {
__nm_trap();
}
}
}
r_1312 = r_1311;
}
r_1313 = r_1312;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1313;
match &*__nm_s.v {
__nm_Tstrata_types_Result_35f0b83f::C0(__f0) => {
v_1314 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_1315 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C0) };
r_1343 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_1315)) };
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1316 = __f0.clone();
t_1317 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_1318 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_1317)) };
t_1319 = t_1318;
t_1321 = 0u64;
t_1322 = (v_1316.len() as u64);
'l_L_1323: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1321) >= (t_1322)) as u8)) != 0 {
break 'l_L_1323;
} else {
}
t_1320 = v_1316[__nm_ix(t_1321)].clone();
{ let __nm_s = t_1319;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
v_1324 = __f0.clone();
t_1325 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_1320);
{ let __nm_s = t_1325;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_1326 = __f0.clone();
r_1329 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C0(v_1326)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_1327 = __f0.clone();
t_1328 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1327);
r_1329 = Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(t_1328)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1329;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
v_1330 = __f0.clone();
t_1331 = { let mut __t = v_1324; let __v = v_1330; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1333 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C0(t_1331)) };
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
v_1332 = __f0.clone();
r_1333 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1332)) };
}
_ => {
__nm_trap();
}
}
}
r_1335 = r_1333;
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
v_1334 = __f0.clone();
r_1335 = Tstrata_types_Result_1842ade8 { v: Arc::new(__nm_Tstrata_types_Result_1842ade8::C1(v_1334)) };
}
_ => {
__nm_trap();
}
}
}
t_1319 = r_1335;
t_1321 = (t_1321).wrapping_add(1u64);
}
{ let __nm_s = t_1319;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1842ade8::C0(__f0) => {
v_1336 = __f0.clone();
t_1337 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1338 = k_std_set_of_array_d9fc5f50_u(t_1337, v_1336);
t_1339 = k_std_set_elements_f0e6db89(t_1338);
t_1340 = Tstd_Option_d074abfb { v: Arc::new(__nm_Tstd_Option_d074abfb::C1(t_1339)) };
r_1342 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C0(t_1340)) };
}
__nm_Tstrata_types_Result_1842ade8::C1(__f0) => {
v_1341 = __f0.clone();
r_1342 = Tstrata_types_Result_b7cb754b { v: Arc::new(__nm_Tstrata_types_Result_b7cb754b::C1(v_1341)) };
}
_ => {
__nm_trap();
}
}
}
r_1343 = r_1342;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1343;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b7cb754b::C0(__f0) => {
v_1344 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_1345 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C0) };
r_1404 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_1345)) };
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1346 = __f0.clone();
t_1347 = Arc::new(Vec::<Tstrata_types_EventKind>::new());
t_1348 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_1347)) };
t_1349 = t_1348;
t_1351 = 0u64;
t_1352 = (v_1346.len() as u64);
'l_L_1353: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1351) >= (t_1352)) as u8)) != 0 {
break 'l_L_1353;
} else {
}
t_1350 = v_1346[__nm_ix(t_1351)].clone();
{ let __nm_s = t_1349;
match &*__nm_s.v {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
v_1354 = __f0.clone();
t_1355 = k_strata_kernel_model_EventKind_new_6678b2bb(t_1350.clone());
{ let __nm_s = t_1355;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e73f096c::C0(__f0) => {
v_1356 = __f0.clone();
t_1357 = k_std_str_starts_with_27c40306_u(t_1350.clone(), Arc::<str>::from("app."));
if (t_1357) != 0 {
t_1358 = k_strata_kernel_debug_str_366768f8(t_1350);
t_1359 = __nm_cat(&*(Arc::<str>::from("the event kind ")), &*(t_1358));
t_1360 = __nm_cat(&*(t_1359), &*(Arc::<str>::from(" is declared by the tenant, and the kernel has no declare-event-kind or emit-event, so no tenant kind is emitted")));
r_1384 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1360)) };
} else {
t_1363 = { let __c0 = t_1350.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_1361(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_1364 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1365 = k_std_array_any_2cbde623_u(t_1363, t_1364);
if (t_1365) != 0 {
r_1383 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C0(v_1356)) };
} else {
t_1366 = k_strata_kernel_debug_str_366768f8(t_1350);
t_1367 = __nm_cat(&*(Arc::<str>::from("the event kind ")), &*(t_1366));
t_1368 = __nm_cat(&*(t_1367), &*(Arc::<str>::from(" is not emitted; the kinds are ")));
t_1369 = k_strata_substrate_subscribe_emitted_kinds_35f865e0(0u8);
t_1370 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1371 = t_1370;
t_1373 = 0u64;
t_1374 = (t_1369.len() as u64);
'l_L_1375: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1373) >= (t_1374)) as u8)) != 0 {
break 'l_L_1375;
} else {
}
t_1372 = t_1369[__nm_ix(t_1373)].clone();
{ let __nm_s = t_1371;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1379 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1372)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1376 = __f0.clone();
t_1377 = __nm_cat(&*(v_1376), &*(Arc::<str>::from(", ")));
t_1378 = __nm_cat(&*(t_1377), &*(t_1372));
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
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1381 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1380 = __f0.clone();
r_1381 = v_1380;
}
_ => {
__nm_trap();
}
}
}
t_1382 = __nm_cat(&*(t_1368), &*(r_1381));
r_1383 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1382)) };
}
r_1384 = r_1383;
}
r_1390 = r_1384;
}
__nm_Tstrata_types_Result_e73f096c::C1(__f0) => {
v_1385 = __f0.clone();
t_1386 = k_strata_kernel_debug_str_366768f8(t_1350);
t_1387 = __nm_cat(&*(t_1386), &*(Arc::<str>::from(" is not an event kind: ")));
t_1388 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_1385);
t_1389 = __nm_cat(&*(t_1387), &*(t_1388));
r_1390 = Tstrata_types_Result_e510a056 { v: Arc::new(__nm_Tstrata_types_Result_e510a056::C1(t_1389)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1390;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e510a056::C0(__f0) => {
v_1391 = __f0.clone();
t_1392 = { let mut __t = v_1354; let __v = v_1391; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1394 = Tstrata_types_Result_35d47933 { v: Arc::new(__nm_Tstrata_types_Result_35d47933::C0(t_1392)) };
}
__nm_Tstrata_types_Result_e510a056::C1(__f0) => {
v_1393 = __f0.clone();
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
v_1395 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstrata_types_Result_35d47933::C0(__f0) => {
v_1397 = __f0.clone();
t_1398 = { (Arc::new(move |_a0: Tstrata_types_EventKind| -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering> { k_strata_types_EventKind_cmp_9d83016f(_a0) }) as Arc<dyn Fn(Tstrata_types_EventKind) -> Arc<dyn Fn(Tstrata_types_EventKind) -> Tstd_Ordering>>) };
t_1399 = k_std_set_of_array_3ee1c7aa_u(t_1398, v_1397);
t_1400 = k_std_set_elements_0b8e40ca(t_1399);
t_1401 = Tstd_Option_c8025b52 { v: Arc::new(__nm_Tstd_Option_c8025b52::C1(t_1400)) };
r_1403 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C0(t_1401)) };
}
__nm_Tstrata_types_Result_35d47933::C1(__f0) => {
v_1402 = __f0.clone();
r_1403 = Tstrata_types_Result_c0ed982e { v: Arc::new(__nm_Tstrata_types_Result_c0ed982e::C1(v_1402)) };
}
_ => {
__nm_trap();
}
}
}
r_1404 = r_1403;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1404;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c0ed982e::C0(__f0) => {
v_1405 = __f0.clone();
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_1406 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
r_1437 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_1406)) };
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_1407 = __f0.clone();
t_1408 = Arc::new(Vec::<Arc<str>>::new());
t_1409 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_1408)) };
t_1410 = t_1409;
t_1412 = 0u64;
t_1413 = (v_1407.len() as u64);
'l_L_1414: loop {
__nm_tick("strata.substrate.subscribe.Selector.from_request");
if ((((t_1412) >= (t_1413)) as u8)) != 0 {
break 'l_L_1414;
} else {
}
t_1411 = v_1407[__nm_ix(t_1412)].clone();
{ let __nm_s = t_1410;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_1415 = __f0.clone();
t_1416 = k_std_str_char_len_96e96389(t_1411.clone());
t_1417 = Big::S(0i64);
t_1418 = __nm_beq(t_1416, t_1417);
t_1419 = Big::S(96i64);
t_1420 = k_std_str_char_len_96e96389(t_1411.clone());
t_1421 = __nm_blt(t_1419, t_1420);
t_1422 = ((t_1418) | (t_1421));
if (t_1422) != 0 {
r_1423 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("a transition name is one to 96 characters"))) };
} else {
r_1423 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1411)) };
}
{ let __nm_s = r_1423;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1424 = __f0.clone();
t_1425 = { let mut __t = v_1415; let __v = v_1424; __nm_push("strata.substrate.subscribe.Selector.from_request", &mut __t, __v); __t };
r_1427 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_1425)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1426 = __f0.clone();
r_1427 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1426)) };
}
_ => {
__nm_trap();
}
}
}
r_1429 = r_1427;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_1428 = __f0.clone();
r_1429 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_1428)) };
}
_ => {
__nm_trap();
}
}
}
t_1410 = r_1429;
t_1412 = (t_1412).wrapping_add(1u64);
}
{ let __nm_s = t_1410;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_1430 = __f0.clone();
t_1431 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1432 = k_std_set_of_array_7ceb5b19_u(t_1431, v_1430);
t_1433 = k_std_set_elements_d9bfcab4(t_1432);
t_1434 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_1433)) };
r_1436 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C0(t_1434)) };
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_1435 = __f0.clone();
r_1436 = Tstrata_types_Result_ec18d034 { v: Arc::new(__nm_Tstrata_types_Result_ec18d034::C1(v_1435)) };
}
_ => {
__nm_trap();
}
}
}
r_1437 = r_1436;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1437;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ec18d034::C0(__f0) => {
v_1438 = __f0.clone();
t_1439 = Tstrata_types_Selector { f_0: v_1344, f_1: v_1405, f_2: v_1280, f_3: v_1314, f_4: v_1438 };
r_1441 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C0(t_1439)) };
}
__nm_Tstrata_types_Result_ec18d034::C1(__f0) => {
v_1440 = __f0.clone();
r_1441 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1440)) };
}
_ => {
__nm_trap();
}
}
}
r_1443 = r_1441;
}
__nm_Tstrata_types_Result_c0ed982e::C1(__f0) => {
v_1442 = __f0.clone();
r_1443 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1442)) };
}
_ => {
__nm_trap();
}
}
}
r_1445 = r_1443;
}
__nm_Tstrata_types_Result_b7cb754b::C1(__f0) => {
v_1444 = __f0.clone();
r_1445 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1444)) };
}
_ => {
__nm_trap();
}
}
}
r_1447 = r_1445;
}
__nm_Tstrata_types_Result_35f0b83f::C1(__f0) => {
v_1446 = __f0.clone();
r_1447 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1446)) };
}
_ => {
__nm_trap();
}
}
}
r_1449 = r_1447;
}
__nm_Tstrata_types_Result_31c6ac90::C1(__f0) => {
v_1448 = __f0.clone();
r_1449 = Tstrata_types_Result_d86f8395 { v: Arc::new(__nm_Tstrata_types_Result_d86f8395::C1(v_1448)) };
}
_ => {
__nm_trap();
}
}
}
return r_1449;
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_112(mut a0: u8) -> u8 {
let mut t_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut t_115: u8 = 0u8;
let mut t_116: Big = Big::default();
let mut t_117: Big = Big::default();
let mut t_118: u8 = 0u8;
let mut t_119: u8 = 0u8;
let mut t_120: Big = Big::default();
let mut t_121: Big = Big::default();
let mut t_122: u8 = 0u8;
let mut t_123: Big = Big::default();
let mut t_124: Big = Big::default();
let mut t_125: u8 = 0u8;
let mut t_126: u8 = 0u8;
let mut t_127: u8 = 0u8;
let mut t_128: Big = Big::default();
let mut t_129: Big = Big::default();
let mut t_130: u8 = 0u8;
let mut t_131: Big = Big::default();
let mut t_132: Big = Big::default();
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
t_113 = Big::S(48i64);
t_114 = __nm_bofu(((a0) as u128));
t_115 = __nm_ble(t_113, t_114);
t_116 = __nm_bofu(((a0) as u128));
t_117 = Big::S(57i64);
t_118 = __nm_ble(t_116, t_117);
t_119 = ((t_115) & (t_118));
t_120 = Big::S(65i64);
t_121 = __nm_bofu(((a0) as u128));
t_122 = __nm_ble(t_120, t_121);
t_123 = __nm_bofu(((a0) as u128));
t_124 = Big::S(70i64);
t_125 = __nm_ble(t_123, t_124);
t_126 = ((t_122) & (t_125));
t_127 = ((t_119) | (t_126));
t_128 = Big::S(97i64);
t_129 = __nm_bofu(((a0) as u128));
t_130 = __nm_ble(t_128, t_129);
t_131 = __nm_bofu(((a0) as u128));
t_132 = Big::S(102i64);
t_133 = __nm_ble(t_131, t_132);
t_134 = ((t_130) & (t_133));
return ((t_127) | (t_134));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_1361(mut cp_1362: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_1362));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_17(mut a0: u8) -> u8 {
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
t_18 = Big::S(48i64);
t_19 = __nm_bofu(((a0) as u128));
t_20 = __nm_ble(t_18, t_19);
t_21 = __nm_bofu(((a0) as u128));
t_22 = Big::S(57i64);
t_23 = __nm_ble(t_21, t_22);
t_24 = ((t_20) & (t_23));
t_25 = Big::S(65i64);
t_26 = __nm_bofu(((a0) as u128));
t_27 = __nm_ble(t_25, t_26);
t_28 = __nm_bofu(((a0) as u128));
t_29 = Big::S(70i64);
t_30 = __nm_ble(t_28, t_29);
t_31 = ((t_27) & (t_30));
t_32 = ((t_24) | (t_31));
t_33 = Big::S(97i64);
t_34 = __nm_bofu(((a0) as u128));
t_35 = __nm_ble(t_33, t_34);
t_36 = __nm_bofu(((a0) as u128));
t_37 = Big::S(102i64);
t_38 = __nm_ble(t_36, t_37);
t_39 = ((t_35) & (t_38));
return ((t_32) | (t_39));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_415(mut a0: u8) -> u8 {
let mut t_416: Big = Big::default();
let mut t_417: Big = Big::default();
let mut t_418: u8 = 0u8;
let mut t_419: Big = Big::default();
let mut t_420: Big = Big::default();
let mut t_421: u8 = 0u8;
let mut t_422: u8 = 0u8;
let mut t_423: Big = Big::default();
let mut t_424: Big = Big::default();
let mut t_425: u8 = 0u8;
let mut t_426: Big = Big::default();
let mut t_427: Big = Big::default();
let mut t_428: u8 = 0u8;
let mut t_429: u8 = 0u8;
let mut t_430: u8 = 0u8;
let mut t_431: Big = Big::default();
let mut t_432: Big = Big::default();
let mut t_433: u8 = 0u8;
let mut t_434: Big = Big::default();
let mut t_435: Big = Big::default();
let mut t_436: u8 = 0u8;
let mut t_437: u8 = 0u8;
t_416 = Big::S(48i64);
t_417 = __nm_bofu(((a0) as u128));
t_418 = __nm_ble(t_416, t_417);
t_419 = __nm_bofu(((a0) as u128));
t_420 = Big::S(57i64);
t_421 = __nm_ble(t_419, t_420);
t_422 = ((t_418) & (t_421));
t_423 = Big::S(65i64);
t_424 = __nm_bofu(((a0) as u128));
t_425 = __nm_ble(t_423, t_424);
t_426 = __nm_bofu(((a0) as u128));
t_427 = Big::S(70i64);
t_428 = __nm_ble(t_426, t_427);
t_429 = ((t_425) & (t_428));
t_430 = ((t_422) | (t_429));
t_431 = Big::S(97i64);
t_432 = __nm_bofu(((a0) as u128));
t_433 = __nm_ble(t_431, t_432);
t_434 = __nm_bofu(((a0) as u128));
t_435 = Big::S(102i64);
t_436 = __nm_ble(t_434, t_435);
t_437 = ((t_433) & (t_436));
return ((t_430) | (t_437));
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_u_l_863(mut a0: u8) -> u8 {
let mut t_864: Big = Big::default();
let mut t_865: Big = Big::default();
let mut t_866: u8 = 0u8;
let mut t_867: Big = Big::default();
let mut t_868: Big = Big::default();
let mut t_869: u8 = 0u8;
let mut t_870: u8 = 0u8;
let mut t_871: Big = Big::default();
let mut t_872: Big = Big::default();
let mut t_873: u8 = 0u8;
let mut t_874: Big = Big::default();
let mut t_875: Big = Big::default();
let mut t_876: u8 = 0u8;
let mut t_877: u8 = 0u8;
let mut t_878: u8 = 0u8;
let mut t_879: Big = Big::default();
let mut t_880: Big = Big::default();
let mut t_881: u8 = 0u8;
let mut t_882: Big = Big::default();
let mut t_883: Big = Big::default();
let mut t_884: u8 = 0u8;
let mut t_885: u8 = 0u8;
t_864 = Big::S(48i64);
t_865 = __nm_bofu(((a0) as u128));
t_866 = __nm_ble(t_864, t_865);
t_867 = __nm_bofu(((a0) as u128));
t_868 = Big::S(57i64);
t_869 = __nm_ble(t_867, t_868);
t_870 = ((t_866) & (t_869));
t_871 = Big::S(65i64);
t_872 = __nm_bofu(((a0) as u128));
t_873 = __nm_ble(t_871, t_872);
t_874 = __nm_bofu(((a0) as u128));
t_875 = Big::S(70i64);
t_876 = __nm_ble(t_874, t_875);
t_877 = ((t_873) & (t_876));
t_878 = ((t_870) | (t_877));
t_879 = Big::S(97i64);
t_880 = __nm_bofu(((a0) as u128));
t_881 = __nm_ble(t_879, t_880);
t_882 = __nm_bofu(((a0) as u128));
t_883 = Big::S(102i64);
t_884 = __nm_ble(t_882, t_883);
t_885 = ((t_881) & (t_884));
return ((t_878) | (t_885));
}

pub fn k_strata_substrate_subscribe_admit_51644478(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9> { k_strata_substrate_subscribe_admit_51644478_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>>) };
}

pub fn k_strata_substrate_subscribe_admit_51644478_l_0(mut cp_8: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9> {
return { let __c0 = a0; let __c1 = cp_8; (Arc::new(move |_a0: Tstrata_types_Selector| -> Tstrata_types_Result_bf6b37d9 { k_strata_substrate_subscribe_admit_51644478_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>) };
}

pub fn k_strata_substrate_subscribe_admit_51644478_l_1(mut cp_4: Tstrata_types_Principal, mut cp_5: Tstrata_types_TenantState, mut a0: Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9 {
let mut t_2: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_6: Big = Big::default();
let mut r_7: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_2 = a0.f_0.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_d074abfb::C0 => {
r_7 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
v_3 = __f0.clone();
t_6 = Big::S(0i64);
r_7 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u(v_3, cp_4, cp_5, t_6);
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_substrate_subscribe_admit_51644478_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut r_3: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_0 = a2.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d074abfb::C0 => {
r_3 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
v_1 = __f0.clone();
t_2 = Big::S(0i64);
r_3 = k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u(v_1, a1, a0, t_2);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_substrate_subscribe_admit_loop0_f8ed4c1a_u(mut a0: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_TenantState, mut a3: Big) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut x_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_6: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_9: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_18: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_25: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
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
__nm_fail("strata.substrate.subscribe.admit/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_3 = a0[__nm_ix(((__nm_btos(a3.clone())) as u64))].clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = a2.f_5.clone();
t_6 = t_5.f_1.clone();
t_7 = k_std_map_has_603daa88_u(t_4, t_6, x_3.clone());
if (t_7) != 0 {
t_8 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_9 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(x_3.clone())) };
t_10 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a2.clone(), a1.clone(), t_8, t_9);
if (t_10) != 0 {
t_11 = Big::S(1i64);
t_12 = __nm_badd(a3, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = t_12;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C30) };
t_14 = x_3.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("the events of ")), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(" have no audience that includes the subscriber")));
t_17 = k_strata_kernel_intent_DomainError_new_996df661_u(t_13, t_16);
r_18 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_17)) };
}
r_24 = r_18;
} else {
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C30) };
t_20 = x_3.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("the events of ")), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" have no audience that includes the subscriber")));
t_23 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_22);
r_24 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_23)) };
}
r_25 = r_24;
} else {
r_25 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
return r_25;
}
}

pub fn k_strata_substrate_subscribe_emitted_kinds_35f865e0(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::<str>::from("TenantCreated"); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("SchemaChanged"); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("MemberChanged"); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::<str>::from("RecordCreated"); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::<str>::from("RecordUpdated"); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::<str>::from("RecordDeleted"); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::<str>::from("AutomationSuspended"); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::<str>::from("SettingChanged"); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = Arc::<str>::from("LedgerEntryPosted"); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut __t, __v); __t };
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_substrate_subscribe_kebab_88d355f9(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_11 = Arc::new(Vec::<Arc<str>>::new());
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.substrate.subscribe.emitted_kinds");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
{ let __v = (&*(t_10.clone()))(t_9[__nm_ix(t_12)].clone()); __nm_push("strata.substrate.subscribe.emitted_kinds", &mut t_11, __v); }
t_12 = (t_12).wrapping_add(1u64);
}
return t_11;
}

pub fn k_strata_substrate_subscribe_kebab_88d355f9(mut a0: Arc<str>) -> Arc<str> {
let mut x_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_3: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_4: u32 = 0u32;
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut r_25: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_28: Big = Big::default();
let mut t_29: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut r_35: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
let mut x_36: Tstd_Tuple2_4b9ecb9a = Tstd_Tuple2_4b9ecb9a::__nm_zero();
x_0 = k_std_str_chars_34ebed42(a0);
t_1 = Big::S(0i64);
t_2 = Tstd_Tuple2_4b9ecb9a { f_0: Arc::<str>::from(""), f_1: t_1 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (x_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.subscribe.kebab");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = x_0[__nm_ix(t_5)].clone();
t_8 = k_std_char_is_ascii_upper_b365f6bf(t_4);
if (t_8) != 0 {
t_9 = Big::S(0i64);
t_10 = t_3.f_1.clone();
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
t_12 = t_3.f_0.clone();
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from("-")));
t_14 = k_std_char_to_lowercase_a5a47ab2(t_4);
t_15 = __nm_cat(&*(t_13), &*(t_14));
t_16 = t_3.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
r_25 = Tstd_Tuple2_4b9ecb9a { f_0: t_15, f_1: t_18 };
} else {
t_19 = t_3.f_0.clone();
t_20 = k_std_char_to_lowercase_a5a47ab2(t_4);
t_21 = __nm_cat(&*(t_19), &*(t_20));
t_22 = t_3.f_1.clone();
t_23 = Big::S(1i64);
t_24 = __nm_badd(t_22, t_23);
r_25 = Tstd_Tuple2_4b9ecb9a { f_0: t_21, f_1: t_24 };
}
r_35 = r_25;
} else {
t_26 = t_3.f_0.clone();
t_27 = Arc::new(Vec::<Big>::new());
t_28 = k_std_char_code_b1b749bb(t_4);
t_29 = { let mut __t = t_27; let __v = t_28; __nm_push("strata.substrate.subscribe.kebab", &mut __t, __v); __t };
t_30 = k_std_unicode_encode_7dd1ca56(t_29);
t_31 = __nm_cat(&*(t_26), &*(t_30));
t_32 = t_3.f_1.clone();
t_33 = Big::S(1i64);
t_34 = __nm_badd(t_32, t_33);
r_35 = Tstd_Tuple2_4b9ecb9a { f_0: t_31, f_1: t_34 };
}
t_3 = r_35;
t_5 = (t_5).wrapping_add(1u64);
}
x_36 = t_3;
return x_36.f_0.clone();
}

pub fn k_strata_substrate_subscribe_kind_of_e1c74888(mut a0: Tstrata_types_EventBody) -> Arc<str> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_3: u64 = 0u64;
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_6: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_7: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_8: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_9: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_10: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_11: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_14: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_15: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_18: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_19: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_20: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_21: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_22: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_23: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_24: u64 = 0u64;
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut r_26: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_0 = __f0.clone();
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(Arc::<str>::from("TenantCreated"));
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
v_3 = __f2.clone();
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(Arc::<str>::from("SchemaChanged"));
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(Arc::<str>::from("MemberChanged"));
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_6 = __f0.clone();
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(Arc::<str>::from("RecordCreated"));
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(Arc::<str>::from("RecordUpdated"));
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_10 = __f0.clone();
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(Arc::<str>::from("RecordDeleted"));
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(Arc::<str>::from("AutomationSuspended"));
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(Arc::<str>::from("SettingChanged"));
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
v_21 = __f4.clone();
v_22 = __f5.clone();
v_23 = __f6.clone();
v_24 = __f7.clone();
v_25 = __f8.clone();
r_26 = k_strata_substrate_subscribe_kebab_88d355f9(Arc::<str>::from("LedgerEntryPosted"));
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

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_0(mut cp_11: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_11; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_notice_9b3ad2f7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_1(mut cp_9: Tstrata_types_TenantState, mut cp_10: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_9; let __c1 = cp_10; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_notice_9b3ad2f7_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_7: Tstrata_types_Principal, mut cp_8: Tstrata_types_Selector, mut a0: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut t_4: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_5: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_6: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
t_4 = k_std_set_empty_e303dcfe();
t_5 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_4)) };
t_6 = Tstrata_kernel_rules_Lookup { f_0: cp_3, f_1: t_5 };
return k_strata_substrate_subscribe_notice_with_f586b1a7_u(t_6, cp_7, cp_8, a0);
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut t_0: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_1: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
t_0 = k_std_set_empty_e303dcfe();
t_1 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_0)) };
t_2 = Tstrata_kernel_rules_Lookup { f_0: a0, f_1: t_1 };
return k_strata_substrate_subscribe_notice_with_f586b1a7_u(t_2, a1, a2, a3);
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> { k_strata_substrate_subscribe_notice_in_5d135ff3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_0(mut cp_13: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_notice_in_5d135ff3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_1(mut cp_11: Tstrata_types_State, mut cp_12: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_notice_in_5d135ff3_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_2(mut cp_3: Tstrata_types_State, mut cp_8: Tstrata_types_Principal, mut cp_9: Tstrata_types_Selector, mut a0: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut t_4: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_5: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_6: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_7: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut r_10: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
t_4 = cp_3.f_1.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_10 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_5 = __f0.clone();
t_6 = cp_3.f_2.clone();
t_7 = Tstrata_kernel_rules_Lookup { f_0: v_5, f_1: t_6 };
r_10 = k_strata_substrate_subscribe_notice_with_f586b1a7_u(t_7, cp_8, cp_9, a0);
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_3: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut r_4: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_4 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_2.clone();
t_3 = Tstrata_kernel_rules_Lookup { f_0: v_1, f_1: t_2 };
r_4 = k_strata_substrate_subscribe_notice_with_f586b1a7_u(t_3, a1, a2, a3);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
let mut x_8: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut x_17: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_18: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_19: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_20: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_31: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut v_32: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_33: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_35: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_37: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_38: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_39: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_41: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut x_44: u8 = 0u8;
let mut v_45: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_46: u8 = 0u8;
let mut x_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
let mut t_49: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_50: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_51: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_57: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_58: u64 = 0u64;
let mut t_59: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_60: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_61: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_62: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_63: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_65: u8 = 0u8;
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_69: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut t_72: u8 = 0u8;
let mut t_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_74: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_75: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_76: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_77: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_78: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_79: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: u8 = 0u8;
let mut t_82: u8 = 0u8;
let mut t_83: u8 = 0u8;
let mut t_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_86: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_87: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_88: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_89: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_90: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_91: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_92: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut v_94: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_95: Tstrata_types_Result_a3385c0e = Tstrata_types_Result_a3385c0e::__nm_zero();
let mut v_96: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_97: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_98: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_99: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_100: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_101: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_102: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut v_103: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_105: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut r_106: u8 = 0u8;
let mut r_107: u8 = 0u8;
let mut r_108: u8 = 0u8;
let mut v_109: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut r_111: u8 = 0u8;
let mut r_112: u8 = 0u8;
let mut t_113: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_114: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_115: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_116: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_117: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_118: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_119: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_120: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_121: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_122: u64 = 0u64;
let mut v_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_125: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: u8 = 0u8;
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: u8 = 0u8;
let mut r_130: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_131: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_132: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_133: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_134: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_135: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
x_8 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
x_17 = { let __c0 = a0.clone(); let __c1 = a1.clone(); let __c2 = a3.f_3.clone(); (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_9(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_18 = a0.f_0.clone();
t_19 = a3.f_0.clone();
t_20 = t_18.f_0.clone();
t_21 = k_strata_types_TenantId_eq_dc38ce95_u(t_19, t_20);
t_22 = ((t_21) ^ (1u8));
if (t_22) != 0 {
r_135 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
} else {
t_23 = k_strata_substrate_subscribe_Selector_admi_6ca3aded_u(a2, a3.clone());
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
r_134 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
} else {
t_25 = a3.f_6.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_26 = __f0.clone();
r_133 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
v_29 = __f2.clone();
t_30 = v_27.f_0.clone();
t_31 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C2(t_30)) };
r_133 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_31)) };
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_43 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_43 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_34 = __f0.clone();
t_35 = a0.f_0.clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_37 = t_35.f_6.clone();
t_38 = k_std_map_get_30473c54_u(t_36, t_37, v_34);
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_42 = 0u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_39 = __f0.clone();
t_40 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_41 = k_strata_kernel_types_owner_role_01c29659(0u8);
r_42 = k_std_set_has_4580e789_u(t_40, v_39, t_41);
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
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_46 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_46 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_45 = __f0.clone();
r_46 = k_strata_types_PrincipalId_eq_f32e258b_u(v_45, v_32);
}
_ => {
__nm_trap();
}
}
}
x_47 = r_46;
t_48 = ((x_44) | (x_47));
if (t_48) != 0 {
t_49 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C3) };
r_50 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_49)) };
} else {
r_50 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_133 = r_50;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_51 = __f0.clone();
t_52 = v_51.f_1.clone();
t_53 = (&*(x_8))(t_52);
t_54 = (&*(x_17))(v_51.clone());
t_55 = ((t_53) & (t_54));
if (t_55) != 0 {
t_56 = v_51.f_1.clone();
t_57 = v_51.f_0.clone();
t_58 = v_51.f_2.clone();
t_59 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C0(t_56, t_57, t_58)) };
r_60 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_59)) };
} else {
r_60 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_133 = r_60;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
t_64 = v_62.f_1.clone();
t_65 = (&*(x_8))(t_64);
t_66 = ((t_65) ^ (1u8));
if (t_66) != 0 {
r_78 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
} else {
t_67 = (&*(x_17.clone()))(v_62.clone());
if (t_67) != 0 {
t_68 = v_62.f_1.clone();
t_69 = v_62.f_0.clone();
t_70 = v_62.f_2.clone();
t_71 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C0(t_68, t_69, t_70)) };
r_77 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_71)) };
} else {
t_72 = (&*(x_17))(v_61);
if (t_72) != 0 {
t_73 = v_62.f_1.clone();
t_74 = v_62.f_0.clone();
t_75 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C1(t_73, t_74)) };
r_76 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_75)) };
} else {
r_76 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_77 = r_76;
}
r_78 = r_77;
}
r_133 = r_78;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_79 = __f0.clone();
t_80 = v_79.f_1.clone();
t_81 = (&*(x_8))(t_80);
t_82 = (&*(x_17))(v_79.clone());
t_83 = ((t_81) & (t_82));
if (t_83) != 0 {
t_84 = v_79.f_1.clone();
t_85 = v_79.f_0.clone();
t_86 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C1(t_84, t_85)) };
r_87 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_86)) };
} else {
r_87 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_133 = r_87;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
v_90 = __f2.clone();
r_133 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
v_93 = __f2.clone();
{ let __nm_s = v_92.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_112 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_112 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C2 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_108 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_108 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_94 = __f0.clone();
t_95 = k_strata_kernel_model_TeamId_new_a5683375(v_93);
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3385c0e::C0(__f0) => {
v_96 = __f0.clone();
r_98 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C1(v_96)) };
}
__nm_Tstrata_types_Result_a3385c0e::C1(__f0) => {
v_97 = __f0.clone();
r_98 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_98;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
r_107 = 0u8;
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_99 = __f0.clone();
t_100 = a0.f_0.clone();
t_101 = t_100.f_5.clone();
t_102 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_101, v_99);
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_f234e490::C0 => {
r_106 = 0u8;
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_103 = __f0.clone();
t_104 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_105 = v_103.f_2.clone();
r_106 = k_std_set_has_f7dc0dff_u(t_104, t_105, v_94);
}
_ => {
__nm_trap();
}
}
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
_ => {
__nm_trap();
}
}
}
r_112 = r_108;
}
__nm_Tstrata_types_SettingLevel::C3 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_111 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_111 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_109 = __f0.clone();
t_110 = v_109.f_0.clone();
r_111 = __nm_seq(&*(t_110), &*(v_93));
}
_ => {
__nm_trap();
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
if (r_112) != 0 {
t_113 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C4(v_91, v_92)) };
r_114 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_113)) };
} else {
r_114 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_133 = r_114;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
v_117 = __f2.clone();
v_118 = __f3.clone();
v_119 = __f4.clone();
v_120 = __f5.clone();
v_121 = __f6.clone();
v_122 = __f7.clone();
v_123 = __f8.clone();
t_124 = a0.f_0.clone();
t_125 = a3.f_3.clone();
t_126 = v_118.f_0.clone();
t_127 = k_strata_kernel_ledger_may_hear_33bcf88c_u(t_124, a1, t_125, v_116, v_117.clone(), t_126);
if (t_127) != 0 {
t_128 = v_118.f_0.clone();
t_129 = __nm_seq(&*(t_128), &*(Arc::<str>::from("")));
if (t_129) != 0 {
r_130 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
} else {
r_130 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(v_118)) };
}
t_131 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C5(v_115, v_117, r_130, v_122)) };
r_132 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_131)) };
} else {
r_132 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_133 = r_132;
}
_ => {
__nm_trap();
}
}
}
r_134 = r_133;
}
r_135 = r_134;
}
return r_135;
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_0(mut cp_1: Tstrata_types_Selector, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_2: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut r_7: u8 = 0u8;
t_2 = cp_1.f_0.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_d074abfb::C0 => {
r_7 = 1u8;
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
v_3 = __f0.clone();
t_6 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
r_7 = k_std_array_any_77ece951_u(t_6, v_3);
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_4(mut cp_5: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_5);
}

pub fn k_strata_substrate_subscribe_notice_with_f586b1a7_u_l_9(mut cp_10: Tstrata_kernel_rules_Lookup, mut cp_11: Tstrata_types_Principal, mut cp_12: Tstrata_types_Timestamp, mut a0: Tstrata_types_Record) -> u8 {
let mut t_13: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_16: u8 = 0u8;
t_13 = k_strata_kernel_read_visible_in_a16c2a52_u(cp_10, cp_11, a0, cp_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_14 = __f0.clone();
r_16 = v_14;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_15 = __f0.clone();
r_16 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_0(mut cp_80: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>> {
return { let __c0 = cp_80; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_1(mut cp_78: Tstrata_types_State, mut cp_79: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>> {
return { let __c0 = cp_78; let __c1 = a0; let __c2 = cp_79; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_2(mut cp_75: Tstrata_types_State, mut cp_76: Tstrata_types_Selector, mut cp_77: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_75; let __c1 = a0; let __c2 = cp_76; let __c3 = cp_77; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_22(mut cp_23: Tstrata_types_SegmentId, mut a0: Tstrata_types_SegmentId) -> u8 {
return k_strata_types_SegmentId_eq_70eafeff_u(a0, cp_23);
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_3(mut cp_71: Tstrata_types_State, mut cp_72: Tstrata_kernel_segments_Segment, mut cp_73: Tstrata_types_Selector, mut cp_74: Tstrata_types_Principal, mut a0: u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_71; let __c1 = cp_72; let __c2 = cp_73; let __c3 = cp_74; let __c4 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_segment_notic_80936d0c_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_34(mut cp_35: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_35);
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_4(mut cp_5: Tstrata_types_State, mut cp_9: Tstrata_kernel_segments_Segment, mut cp_19: Tstrata_types_Selector, mut cp_38: Tstrata_types_Principal, mut cp_57: u64, mut a0: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1 {
let mut t_6: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_7: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_8: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_10: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_11: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_15: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_20: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_24: Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>);
let mut r_25: u8 = 0u8;
let mut t_26: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut t_27: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut v_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_29: u8 = 0u8;
let mut v_30: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut t_32: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_33: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_36: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut r_37: u8 = 0u8;
let mut t_39: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_40: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: u8 = 0u8;
let mut t_43: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_44: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_45: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_46: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_47: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_48: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_49: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_50: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_51: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_52: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_53: u8 = 0u8;
let mut t_54: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_55: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_56: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_58: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_59: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_61: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_62: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_64: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_65: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_66: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_67: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_68: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_69: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_70: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
t_6 = cp_5.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_70 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_7 = __f0.clone();
t_8 = a0.f_4.clone();
t_10 = a0.f_0.clone();
t_11 = v_7.f_0.clone();
t_12 = k_strata_types_TenantId_eq_dc38ce95_u(t_10, t_11);
t_13 = ((t_12) ^ (1u8));
t_14 = cp_9.f_0.clone();
t_15 = t_8.f_0.clone();
t_16 = k_strata_types_SegmentId_eq_70eafeff_u(t_14, t_15);
t_17 = ((t_16) ^ (1u8));
t_18 = ((t_13) | (t_17));
if (t_18) != 0 {
r_69 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
} else {
t_20 = cp_19.f_2.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_349df6dc::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_349df6dc::C1(__f0) => {
v_21 = __f0.clone();
t_24 = { let __c0 = t_8.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_SegmentId| -> u8 { k_strata_substrate_subscribe_segment_notic_80936d0c_l_22(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>) };
r_25 = k_std_array_any_d75e727c_u(t_24, v_21);
}
_ => {
__nm_trap();
}
}
}
if (r_25) != 0 {
t_26 = cp_19.f_1.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_c8025b52::C0 => {
t_27 = cp_19.f_4.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
r_29 = 1u8;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_28 = __f0.clone();
r_29 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_31 = r_29;
}
__nm_Tstd_Option_c8025b52::C1(__f0) => {
v_30 = __f0.clone();
r_31 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_31) != 0 {
t_32 = cp_19.f_0.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_d074abfb::C0 => {
r_37 = 1u8;
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
v_33 = __f0.clone();
t_36 = { let __c0 = cp_9.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_subscribe_segment_notic_80936d0c_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
r_37 = k_std_array_any_77ece951_u(t_36, v_33);
}
_ => {
__nm_trap();
}
}
}
if (r_37) != 0 {
t_39 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_7.clone(), cp_38.clone(), cp_9.clone());
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_40 = __f0.clone();
r_42 = 1u8;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_41 = __f0.clone();
r_42 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_42) != 0 {
t_43 = cp_5.f_2.clone();
t_44 = Tstrata_kernel_rules_Lookup { f_0: v_7.clone(), f_1: t_43 };
t_45 = t_8.f_1.clone();
t_46 = k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(t_44, cp_9.clone(), t_45);
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_47 = __f0.clone();
{ let __nm_s = v_47;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_62 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_48 = __f0.clone();
t_49 = cp_5.f_2.clone();
t_50 = Tstrata_kernel_rules_Lookup { f_0: v_7, f_1: t_49 };
t_51 = a0.f_1.clone();
t_52 = k_strata_kernel_segments_member_visible_1e130fae_u(t_50, cp_38, cp_9, v_48, t_51);
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_53 = __f0.clone();
if (v_53) != 0 {
t_54 = t_8.f_0.clone();
t_55 = t_8.f_1.clone();
t_56 = t_8.f_2.clone();
t_58 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C6(t_54, t_55, t_56, cp_57)) };
r_59 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_58)) };
} else {
r_59 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_61 = r_59;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_60 = __f0.clone();
r_61 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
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
r_64 = r_62;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_63 = __f0.clone();
r_64 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
} else {
r_65 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_66 = r_65;
} else {
r_66 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_67 = r_66;
} else {
r_67 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_68 = r_67;
} else {
r_68 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_69 = r_68;
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
return r_70;
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Selector, mut a3: Tstrata_kernel_segments_Segment, mut a4: u64, mut a5: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1 {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_3: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_4: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstd_Option_349df6dc = Tstd_Option_349df6dc::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstrata_types_SegmentId) -> u8> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>);
let mut r_17: u8 = 0u8;
let mut t_18: Tstd_Option_c8025b52 = Tstd_Option_c8025b52::__nm_zero();
let mut t_19: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut v_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_21: u8 = 0u8;
let mut v_22: Arc<Vec<Tstrata_types_EventKind>> = Arc::new(Vec::new());
let mut r_23: u8 = 0u8;
let mut t_24: Tstd_Option_d074abfb = Tstd_Option_d074abfb::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_28: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut r_29: u8 = 0u8;
let mut t_30: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_33: u8 = 0u8;
let mut t_34: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_35: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_36: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_37: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_40: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_41: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_42: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_43: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_44: u8 = 0u8;
let mut t_45: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_46: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_47: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_48: Tstrata_substrate_subscribe_Notice = Tstrata_substrate_subscribe_Notice::__nm_zero();
let mut r_49: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_52: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_55: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_56: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_57: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_58: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_59: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
let mut r_60: Tstd_Option_01c4cef1 = Tstd_Option_01c4cef1::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_60 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a5.f_4.clone();
t_3 = a5.f_0.clone();
t_4 = v_1.f_0.clone();
t_5 = k_strata_types_TenantId_eq_dc38ce95_u(t_3, t_4);
t_6 = ((t_5) ^ (1u8));
t_7 = a3.f_0.clone();
t_8 = t_2.f_0.clone();
t_9 = k_strata_types_SegmentId_eq_70eafeff_u(t_7, t_8);
t_10 = ((t_9) ^ (1u8));
t_11 = ((t_6) | (t_10));
if (t_11) != 0 {
r_59 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
} else {
t_12 = a2.f_2.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_349df6dc::C0 => {
r_17 = 0u8;
}
__nm_Tstd_Option_349df6dc::C1(__f0) => {
v_13 = __f0.clone();
t_16 = { let __c0 = t_2.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_SegmentId| -> u8 { k_strata_substrate_subscribe_segment_notic_80936d0c_u_l_14(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> u8>) };
r_17 = k_std_array_any_d75e727c_u(t_16, v_13);
}
_ => {
__nm_trap();
}
}
}
if (r_17) != 0 {
t_18 = a2.f_1.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_c8025b52::C0 => {
t_19 = a2.f_4.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
r_21 = 1u8;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_20 = __f0.clone();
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
v_22 = __f0.clone();
r_23 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
t_24 = a2.f_0.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_d074abfb::C0 => {
r_29 = 1u8;
}
__nm_Tstd_Option_d074abfb::C1(__f0) => {
v_25 = __f0.clone();
t_28 = { let __c0 = a3.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_subscribe_segment_notic_80936d0c_u_l_26(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
r_29 = k_std_array_any_77ece951_u(t_28, v_25);
}
_ => {
__nm_trap();
}
}
}
if (r_29) != 0 {
t_30 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_1.clone(), a1.clone(), a3.clone());
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_31 = __f0.clone();
r_33 = 1u8;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_32 = __f0.clone();
r_33 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_33) != 0 {
t_34 = a0.f_2.clone();
t_35 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: t_34 };
t_36 = t_2.f_1.clone();
t_37 = k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(t_35, a3.clone(), t_36);
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_38 = __f0.clone();
{ let __nm_s = v_38;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_52 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0.clone();
t_40 = a0.f_2.clone();
t_41 = Tstrata_kernel_rules_Lookup { f_0: v_1, f_1: t_40 };
t_42 = a5.f_1.clone();
t_43 = k_strata_kernel_segments_member_visible_1e130fae_u(t_41, a1, a3, v_39, t_42);
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_44 = __f0.clone();
if (v_44) != 0 {
t_45 = t_2.f_0.clone();
t_46 = t_2.f_1.clone();
t_47 = t_2.f_2.clone();
t_48 = Tstrata_substrate_subscribe_Notice { v: Arc::new(__nm_Tstrata_substrate_subscribe_Notice::C6(t_45, t_46, t_47, a4)) };
r_49 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C1(t_48)) };
} else {
r_49 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_51 = r_49;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_50 = __f0.clone();
r_51 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
_ => {
__nm_trap();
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
r_54 = r_52;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_53 = __f0.clone();
r_54 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_54;
} else {
r_55 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_56 = r_55;
} else {
r_56 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_57 = r_56;
} else {
r_57 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_58 = r_57;
} else {
r_58 = Tstd_Option_01c4cef1 { v: Arc::new(__nm_Tstd_Option_01c4cef1::C0) };
}
r_59 = r_58;
}
r_60 = r_59;
}
_ => {
__nm_trap();
}
}
}
return r_60;
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_u_l_14(mut cp_15: Tstrata_types_SegmentId, mut a0: Tstrata_types_SegmentId) -> u8 {
return k_strata_types_SegmentId_eq_70eafeff_u(a0, cp_15);
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_u_l_26(mut cp_27: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_27);
}

