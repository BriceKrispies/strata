#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_aggregates_cyc_1::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_erasure::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub struct Tstrata_kernel_retention_DuePage {
pub f_0: Arc<Vec<Tstrata_types_Record>>,
pub f_1: Tstd_Option_7793767e,
pub f_2: u8,
}

impl Tstrata_kernel_retention_DuePage {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_retention_DuePage { f_0: Arc::new(Vec::new()), f_1: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_2: 0u8 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_faa702cf {
C0(Tstrata_kernel_retention_DuePage),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_faa702cf { pub v: Arc<__nm_Tstrata_types_Result_faa702cf> }

impl Tstrata_types_Result_faa702cf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(Tstrata_kernel_retention_DuePage { f_0: Arc::new(Vec::new()), f_1: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_2: 0u8 })) } }
}

pub fn k_strata_kernel_retention_DAY_MS_182bea12(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_retention_cutoff_c18b6553_u(mut a0: Tstrata_types_RetentionRule, mut a1: Tstrata_types_Timestamp) -> i64 {
let mut t_0: u32 = 0u32;
let mut t_1: Big = Big::default();
let mut t_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: i64 = 0i64;
let mut t_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut r_12: Big = Big::default();
t_0 = a0.f_0.clone();
t_1 = __nm_bofu(((t_0) as u128));
t_2 = k_strata_kernel_retention_DAY_MS_182bea12(0u8);
t_3 = __nm_bofs(((t_2) as i128));
x_4 = __nm_bmul(t_1, t_3);
t_5 = a1.f_0.clone();
t_6 = __nm_bofs(((t_5) as i128));
x_7 = __nm_bsub(t_6, x_4);
t_8 = __nm_blit("9223372036854775808");
t_9 = __nm_bneg(t_8);
t_10 = __nm_blt(x_7.clone(), t_9);
if (t_10) != 0 {
t_11 = __nm_blit("9223372036854775808");
r_12 = __nm_bneg(t_11);
} else {
r_12 = x_7;
}
if (((__nm_blt(r_12.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), r_12.clone())))) != 0 {
__nm_fail("strata.kernel.retention.cutoff", &*(Arc::<str>::from("i64 out of range")));
} else {
}
return ((__nm_btos(r_12)) as i64);
}

pub fn k_strata_kernel_retention_due_need_2ab47f41(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19> { k_strata_kernel_retention_due_need_2ab47f41_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>>) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_l_0(mut cp_33: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19> {
return { let __c0 = cp_33; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_7793767e| -> Tstd_Option_d7d56b19 { k_strata_kernel_retention_due_need_2ab47f41_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_l_1(mut cp_2: Tstrata_types_ObjectTypeDef, mut cp_25: Tstrata_types_Timestamp, mut a0: Tstd_Option_7793767e) -> Tstd_Option_d7d56b19 {
let mut t_3: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_4: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_5: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_9: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: u32 = 0u32;
let mut t_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_15: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: u32 = 0u32;
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: i64 = 0i64;
let mut t_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_24: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_26: i64 = 0i64;
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_29: Big = Big::default();
let mut t_30: u32 = 0u32;
let mut r_31: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_32: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_3 = cp_2.f_4.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_32 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_4 = __f0.clone();
t_5 = v_4.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
t_6 = cp_2.f_0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_9 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_1.clone();
r_9 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_10.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_11 = ((__nm_btos(t_10)) as u32);
r_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_6, r_9, t_11)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
t_12 = cp_2.f_0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_15 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_1.clone();
r_15 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
t_16 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_16.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_17 = ((__nm_btos(t_16)) as u32);
r_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_12, r_15, t_17)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_18 = __f0.clone();
t_19 = cp_2.f_0.clone();
t_20 = __nm_blit("9223372036854775808");
t_21 = __nm_bneg(t_20);
if (((__nm_blt(t_21.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_21.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_22 = ((__nm_btos(t_21)) as i64);
t_23 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_22)) };
t_24 = Tstrata_types_IndexBound { f_0: t_23, f_1: 1u8 };
t_26 = k_strata_kernel_retention_cutoff_c18b6553_u(v_4, cp_25);
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_26)) };
t_28 = Tstrata_types_IndexBound { f_0: t_27, f_1: 1u8 };
t_29 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_29.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_30 = ((__nm_btos(t_29)) as u32);
r_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(t_19, v_18, t_24, t_28, 0u8, a0, t_30)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(r_31)) };
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Timestamp, mut a2: Tstd_Option_7793767e) -> Tstd_Option_d7d56b19 {
let mut t_0: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_1: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_2: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_6: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: u32 = 0u32;
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_12: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: u32 = 0u32;
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: i64 = 0i64;
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_21: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_22: i64 = 0i64;
let mut t_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_24: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_25: Big = Big::default();
let mut t_26: u32 = 0u32;
let mut r_27: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_28: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_28 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
t_3 = a0.f_0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_6 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_4 = __f0.clone();
t_5 = v_4.f_1.clone();
r_6 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_5)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_7.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_8 = ((__nm_btos(t_7)) as u32);
r_27 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_3, r_6, t_8)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
t_9 = a0.f_0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_12 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_1.clone();
r_12 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_13 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_14 = ((__nm_btos(t_13)) as u32);
r_27 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_9, r_12, t_14)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_15 = __f0.clone();
t_16 = a0.f_0.clone();
t_17 = __nm_blit("9223372036854775808");
t_18 = __nm_bneg(t_17);
if (((__nm_blt(t_18.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_18.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_19 = ((__nm_btos(t_18)) as i64);
t_20 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_19)) };
t_21 = Tstrata_types_IndexBound { f_0: t_20, f_1: 1u8 };
t_22 = k_strata_kernel_retention_cutoff_c18b6553_u(v_1, a1);
t_23 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_22)) };
t_24 = Tstrata_types_IndexBound { f_0: t_23, f_1: 1u8 };
t_25 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_25.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_26 = ((__nm_btos(t_25)) as u32);
r_27 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(t_16, v_15, t_21, t_24, 0u8, a2, t_26)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(r_27)) };
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_retention_due_page_182e01fb(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>> { k_strata_kernel_retention_due_page_182e01fb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_0(mut cp_97: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>> {
return { let __c0 = a0; let __c1 = cp_97; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf> { k_strata_kernel_retention_due_page_182e01fb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_1(mut cp_95: Tstrata_types_ObjectTypeDef, mut cp_96: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf> {
return { let __c0 = cp_95; let __c1 = a0; let __c2 = cp_96; (Arc::new(move |_a0: Tstd_Option_7793767e| -> Tstrata_types_Result_faa702cf { k_strata_kernel_retention_due_page_182e01fb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_2(mut cp_3: Tstrata_types_ObjectTypeDef, mut cp_4: Tstrata_types_Timestamp, mut cp_10: Tstrata_kernel_rules_Lookup, mut a0: Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf {
let mut x_5: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_7: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_8: Tstrata_kernel_retention_DuePage = Tstrata_kernel_retention_DuePage::__nm_zero();
let mut v_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_11: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_12: u8 = 0u8;
let mut x_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_15: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_16: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_19: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_20: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_21: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_22: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_31: u32 = 0u32;
let mut t_39: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_40: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_41: Big = Big::default();
let mut x_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut r_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_49: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_52: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_53: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_54: u8 = 0u8;
let mut v_55: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_56: u32 = 0u32;
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_59: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_60: Arc<str> = Arc::<str>::from("");
let mut v_61: u8 = 0u8;
let mut v_62: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_63: u32 = 0u32;
let mut v_64: Arc<str> = Arc::<str>::from("");
let mut r_65: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_66: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: u8 = 0u8;
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut x_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_74: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_75: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_76: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_78: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_79: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_80: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_81: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_82: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut x_83: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_87: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_88: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_89: Big = Big::default();
let mut x_90: u8 = 0u8;
let mut t_91: Tstrata_kernel_retention_DuePage = Tstrata_kernel_retention_DuePage::__nm_zero();
let mut t_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_93: Tstrata_types_Result_faa702cf = Tstrata_types_Result_faa702cf::__nm_zero();
let mut r_94: Tstrata_types_Result_faa702cf = Tstrata_types_Result_faa702cf::__nm_zero();
x_5 = k_strata_kernel_retention_due_need_2ab47f41_u(cp_3.clone(), cp_4.clone(), a0);
{ let __nm_s = x_5;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_6 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_7 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
t_8 = Tstrata_kernel_retention_DuePage { f_0: t_6, f_1: t_7, f_2: 0u8 };
r_94 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_8)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_9 = __f0.clone();
t_11 = cp_10.f_1.clone();
t_12 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_11, v_9.clone());
if (t_12) != 0 {
x_13 = cp_3.f_0.clone();
x_14 = x_13;
x_15 = cp_10.f_0.clone();
x_16 = cp_10.f_1.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = x_15.f_7.clone();
t_19 = k_std_map_get_c0f25c9a_u(t_17, t_18, x_14);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_21 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_20 = __f0.clone();
r_21 = k_std_map_values_f3310c06(v_20);
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_28 = __f0.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
t_39 = { let __c0 = v_30; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_retention_due_page_182e01fb_l_32(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_40 = k_std_array_filter_7cea53a3_u(t_39, x_22);
x_41 = __nm_bofu(((v_31) as u128));
x_42 = __nm_bofu((((x_40.len() as u64)) as u128));
t_43 = Big::S(0i64);
t_44 = __nm_blt(x_41.clone(), x_42.clone());
if (t_44) != 0 {
r_45 = x_41;
} else {
r_45 = x_42;
}
t_46 = __nm_bofu((((x_40.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(r_45.clone(), Big::S(0i64))) | (((__nm_blt(t_46.clone(), t_43.clone())) | (__nm_blt(__nm_bsub(t_46.clone(), t_43.clone()), r_45.clone())))))))) != 0 {
__nm_fail("strata.kernel.retention.due_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_65 = __nm_arr_slice("strata.kernel.retention.due_page", x_40, ((__nm_btos(t_43)) as u64), ((__nm_btos(r_45)) as u64));
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_49 = __f0.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
v_52 = __f2.clone();
v_53 = __f3.clone();
v_54 = __f4.clone();
v_55 = __f5.clone();
v_56 = __f6.clone();
r_65 = k_strata_kernel_query_plan_index_page_b3ecd293_u(x_22, v_51, v_52, v_53, v_54, v_55, v_56);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
v_59 = __f2.clone();
v_60 = __f3.clone();
v_61 = __f4.clone();
v_62 = __f5.clone();
v_63 = __f6.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_64 = __f0.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
_ => {
__nm_trap();
}
}
}
x_66 = r_65;
x_67 = __nm_bofu((((x_66.len() as u64)) as u128));
t_68 = Big::S(0i64);
t_69 = __nm_blt(t_68, x_67.clone());
if (t_69) != 0 {
t_70 = Big::S(1i64);
t_71 = __nm_bsub(x_67.clone(), t_70);
t_72 = __nm_bofu((((x_66.len() as u64)) as u128));
if (((__nm_blt(t_71.clone(), Big::S(0i64))) | (__nm_ble(t_72, t_71.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_73 = x_66[__nm_ix(((__nm_btos(t_71)) as u64))].clone();
t_74 = cp_3.f_4.clone();
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_79 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_75 = __f0.clone();
t_76 = v_75.f_1.clone();
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_78 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_78 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_77 = __f0.clone();
r_78 = k_strata_kernel_state_Record_get_4ef205d7_u(x_73.clone(), v_77);
}
_ => {
__nm_trap();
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
t_80 = x_73.f_0.clone();
t_81 = Tstrata_types_IndexPosition { f_0: r_79, f_1: t_80 };
r_82 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_81)) };
} else {
r_82 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
}
x_83 = r_82;
t_87 = { let __c0 = cp_3; let __c1 = cp_4; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_retention_due_page_182e01fb_l_84(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_88 = k_std_array_filter_7cea53a3_u(t_87, x_66);
t_89 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_90 = __nm_ble(t_89, x_67);
t_91 = Tstrata_kernel_retention_DuePage { f_0: x_88, f_1: x_83, f_2: x_90 };
r_93 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_91)) };
} else {
t_92 = k_strata_kernel_rules_insufficient_f1fa08ec(v_9);
r_93 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C1(t_92)) };
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
return r_94;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_32(mut cp_33: Tstd_Option_9c2dd50d, mut a0: Tstrata_types_Record) -> u8 {
let mut v_34: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: u64 = 0u64;
let mut r_38: u8 = 0u8;
{ let __nm_s = cp_33;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_38 = 1u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_34 = __f0.clone();
t_35 = v_34.f_0.clone();
t_36 = a0.f_0.clone();
t_37 = t_36.f_0.clone();
r_38 = (((t_35) < (t_37)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_84(mut cp_85: Tstrata_types_ObjectTypeDef, mut cp_86: Tstrata_types_Timestamp, mut a0: Tstrata_types_Record) -> u8 {
return k_strata_kernel_retention_ended_a1e8debd_u(cp_85, a0, cp_86);
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_Timestamp, mut a3: Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf {
let mut x_0: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_3: Tstrata_kernel_retention_DuePage = Tstrata_kernel_retention_DuePage::__nm_zero();
let mut v_4: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_5: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_6: u8 = 0u8;
let mut x_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_10: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_13: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_14: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_25: u32 = 0u32;
let mut t_33: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_34: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_35: Big = Big::default();
let mut x_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut r_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_43: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_45: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_46: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_47: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_48: u8 = 0u8;
let mut v_49: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_50: u32 = 0u32;
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_53: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut v_55: u8 = 0u8;
let mut v_56: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_57: u32 = 0u32;
let mut v_58: Arc<str> = Arc::<str>::from("");
let mut r_59: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_60: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut x_67: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_68: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_69: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_70: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut v_71: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_72: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_74: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_75: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_76: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut x_77: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_82: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_83: Big = Big::default();
let mut x_84: u8 = 0u8;
let mut t_85: Tstrata_kernel_retention_DuePage = Tstrata_kernel_retention_DuePage::__nm_zero();
let mut t_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_faa702cf = Tstrata_types_Result_faa702cf::__nm_zero();
let mut r_88: Tstrata_types_Result_faa702cf = Tstrata_types_Result_faa702cf::__nm_zero();
x_0 = k_strata_kernel_retention_due_need_2ab47f41_u(a1.clone(), a2.clone(), a3);
{ let __nm_s = x_0;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_1 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_2 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
t_3 = Tstrata_kernel_retention_DuePage { f_0: t_1, f_1: t_2, f_2: 0u8 };
r_88 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_3)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_4 = __f0.clone();
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_5, v_4.clone());
if (t_6) != 0 {
x_7 = a1.f_0.clone();
x_8 = x_7;
x_9 = a0.f_0.clone();
x_10 = a0.f_1.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = x_9.f_7.clone();
t_13 = k_std_map_get_c0f25c9a_u(t_11, t_12, x_8);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_15 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_14 = __f0.clone();
r_15 = k_std_map_values_f3310c06(v_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
{ let __nm_s = v_4;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_22 = __f0.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
t_33 = { let __c0 = v_24; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_retention_due_page_182e01fb_u_l_26(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_34 = k_std_array_filter_7cea53a3_u(t_33, x_16);
x_35 = __nm_bofu(((v_25) as u128));
x_36 = __nm_bofu((((x_34.len() as u64)) as u128));
t_37 = Big::S(0i64);
t_38 = __nm_blt(x_35.clone(), x_36.clone());
if (t_38) != 0 {
r_39 = x_35;
} else {
r_39 = x_36;
}
t_40 = __nm_bofu((((x_34.len() as u64)) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (((__nm_blt(r_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_37.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_37.clone()), r_39.clone())))))))) != 0 {
__nm_fail("strata.kernel.retention.due_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_59 = __nm_arr_slice("strata.kernel.retention.due_page", x_34, ((__nm_btos(t_37)) as u64), ((__nm_btos(r_39)) as u64));
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_43 = __f0.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
v_47 = __f3.clone();
v_48 = __f4.clone();
v_49 = __f5.clone();
v_50 = __f6.clone();
r_59 = k_strata_kernel_query_plan_index_page_b3ecd293_u(x_16, v_45, v_46, v_47, v_48, v_49, v_50);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
v_53 = __f2.clone();
v_54 = __f3.clone();
v_55 = __f4.clone();
v_56 = __f5.clone();
v_57 = __f6.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_58 = __f0.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
x_61 = __nm_bofu((((x_60.len() as u64)) as u128));
t_62 = Big::S(0i64);
t_63 = __nm_blt(t_62, x_61.clone());
if (t_63) != 0 {
t_64 = Big::S(1i64);
t_65 = __nm_bsub(x_61.clone(), t_64);
t_66 = __nm_bofu((((x_60.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_65.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_67 = x_60[__nm_ix(((__nm_btos(t_65)) as u64))].clone();
t_68 = a1.f_4.clone();
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_73 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_69 = __f0.clone();
t_70 = v_69.f_1.clone();
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_72 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_72 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_71 = __f0.clone();
r_72 = k_strata_kernel_state_Record_get_4ef205d7_u(x_67.clone(), v_71);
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
t_74 = x_67.f_0.clone();
t_75 = Tstrata_types_IndexPosition { f_0: r_73, f_1: t_74 };
r_76 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_75)) };
} else {
r_76 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
}
x_77 = r_76;
t_81 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_retention_due_page_182e01fb_u_l_78(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_82 = k_std_array_filter_7cea53a3_u(t_81, x_60);
t_83 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_84 = __nm_ble(t_83, x_61);
t_85 = Tstrata_kernel_retention_DuePage { f_0: x_82, f_1: x_77, f_2: x_84 };
r_87 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_85)) };
} else {
t_86 = k_strata_kernel_rules_insufficient_f1fa08ec(v_4);
r_87 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C1(t_86)) };
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
return r_88;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u_l_26(mut cp_27: Tstd_Option_9c2dd50d, mut a0: Tstrata_types_Record) -> u8 {
let mut v_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_31: u64 = 0u64;
let mut r_32: u8 = 0u8;
{ let __nm_s = cp_27;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_32 = 1u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_28 = __f0.clone();
t_29 = v_28.f_0.clone();
t_30 = a0.f_0.clone();
t_31 = t_30.f_0.clone();
r_32 = (((t_29) < (t_31)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u_l_78(mut cp_79: Tstrata_types_ObjectTypeDef, mut cp_80: Tstrata_types_Timestamp, mut a0: Tstrata_types_Record) -> u8 {
return k_strata_kernel_retention_ended_a1e8debd_u(cp_79, a0, cp_80);
}

pub fn k_strata_kernel_retention_ended_a1e8debd_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Timestamp) -> u8 {
let mut t_0: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_1: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_2: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_3: i64 = 0i64;
let mut t_4: i64 = 0i64;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_retention_start_of_e3f43516_u(v_1.clone(), a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_retention_cutoff_c18b6553_u(v_1, a2);
r_5 = (((v_3) <= (t_4)) as u8);
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_retention_needs_28aea3e9_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_3: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_4: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_33: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_37: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_38: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_39: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_40: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_41: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_42: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_43: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_44: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_45: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_46: u64 = 0u64;
let mut v_47: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_48: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_52: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_53: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_56: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_57: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_59: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_64: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_74: Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstd_Tuple3_1c1ab26c| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed>);
let mut t_75: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_76: u64 = 0u64;
let mut t_77: u64 = 0u64;
let mut t_79: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_80: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_83: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_84: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_85: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_86: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_87: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_88: u64 = 0u64;
let mut v_89: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_90: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_91: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_93: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
v_33 = __f3.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
v_41 = __f4.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
v_45 = __f3.clone();
v_46 = __f4.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_50 = __f0.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_51 = __f0.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
t_56 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_57 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_58 = t_57;
t_60 = 0u64;
t_61 = (v_55.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.retention.needs");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = v_55[__nm_ix(t_60)].clone();
t_63 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_64 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_54.clone(), t_59.clone())) };
t_65 = { let mut __t = t_63; let __v = t_64; __nm_push("strata.kernel.retention.needs", &mut __t, __v); __t };
t_66 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(a0.clone(), v_54.clone());
t_74 = { let __c0 = t_59; (Arc::new(move |_a0: Tstd_Tuple3_1c1ab26c| -> Tstrata_types_StateNeed { k_strata_kernel_retention_needs_28aea3e9_u_l_67(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed>) };
t_75 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_76 = 0u64;
t_77 = (t_66.len() as u64);
'l_L_78: loop {
__nm_tick("strata.kernel.retention.needs");
if ((((t_76) >= (t_77)) as u8)) != 0 {
break 'l_L_78;
} else {
}
{ let __v = (&*(t_74.clone()))(t_66[__nm_ix(t_76)].clone()); __nm_push("strata.kernel.retention.needs", &mut t_75, __v); }
t_76 = (t_76).wrapping_add(1u64);
}
t_79 = k_std_array_concat_9cd32787_u(t_65, t_75);
t_58 = k_std_array_concat_9cd32787_u(t_58, t_79);
t_60 = (t_60).wrapping_add(1u64);
}
t_80 = k_std_set_of_array_e6506419_u(t_56, t_58);
r_93 = k_std_set_elements_51b64cf8(t_80);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
v_88 = __f2.clone();
v_89 = __f3.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
r_93 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
return r_93;
}

pub fn k_strata_kernel_retention_needs_28aea3e9_u_l_67(mut cp_72: Tstrata_types_RecordId, mut a0: Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed {
let mut t_68: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_70: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_71: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_68 = a0.f_0.clone();
t_69 = t_68.f_0.clone();
t_70 = a0.f_1.clone();
t_71 = t_70.f_0.clone();
t_73 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(cp_72)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_69, t_71, t_73)) };
}

pub fn k_strata_kernel_retention_start_of_e3f43516_u(mut a0: Tstrata_types_RetentionRule, mut a1: Tstrata_types_Record) -> Tstd_Option_960e8fd3 {
let mut t_0: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_2: i64 = 0i64;
let mut t_3: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_4: i64 = 0i64;
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: i64 = 0i64;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_13: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_14: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
t_1 = a1.f_4.clone();
t_2 = t_1.f_0.clone();
r_14 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_2)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
t_3 = a1.f_5.clone();
t_4 = t_3.f_0.clone();
r_14 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_4)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_5 = __f0.clone();
t_6 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, v_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_7 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_8 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_9 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_10 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_10)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_11 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_12 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

