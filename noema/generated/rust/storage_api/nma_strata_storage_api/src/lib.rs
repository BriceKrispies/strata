#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_char::*;
use nma_std_cmp::*;
use nma_std_crypto::*;
use nma_std_eq::*;
use nma_std_int::*;
use nma_std_set::*;
use nma_std_str_cyc_1::*;
use nma_std_str_cyc_2::*;
use nma_std_str_cyc_3::*;
use nma_std_utf8::*;
use nma_strata_kernel::*;
use nma_strata_types::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_05a0cbd6 {
C0,
C1(Tstrata_storage_api_jobs_JobState),
}
#[derive(Clone)]
pub struct Tstd_Option_05a0cbd6 { pub v: Arc<__nm_Tstd_Option_05a0cbd6> }

impl Tstd_Option_05a0cbd6 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c559b642e83f6aacc() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_1758e262 {
C0,
C1(Tstrata_storage_api_jobs_ExceptionKind),
}
#[derive(Clone)]
pub struct Tstd_Option_1758e262 { pub v: Arc<__nm_Tstd_Option_1758e262> }

impl Tstd_Option_1758e262 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c00f17f097e031b06() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_4d7b0abf {
C0,
C1(Tstrata_storage_api_audit_chain_AuditAnchor),
}
#[derive(Clone)]
pub struct Tstd_Option_4d7b0abf { pub v: Arc<__nm_Tstd_Option_4d7b0abf> }

impl Tstd_Option_4d7b0abf {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c3dd774eb417aaf22() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_5a6bc32e {
C0,
C1(Tstrata_storage_api_sealed_Token),
}
#[derive(Clone)]
pub struct Tstd_Option_5a6bc32e { pub v: Arc<__nm_Tstd_Option_5a6bc32e> }

impl Tstd_Option_5a6bc32e {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c3ad1787428ccb6fc() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_989b34ae {
C0,
C1(Tstrata_storage_api_audit_chain_ChainedAuditEntry),
}
#[derive(Clone)]
pub struct Tstd_Option_989b34ae { pub v: Arc<__nm_Tstd_Option_989b34ae> }

impl Tstd_Option_989b34ae {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_cfc5efcda40ded5e9() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_ae842b6e {
C0,
C1(Tstrata_storage_api_jobs_RunState),
}
#[derive(Clone)]
pub struct Tstd_Option_ae842b6e { pub v: Arc<__nm_Tstd_Option_ae842b6e> }

impl Tstd_Option_ae842b6e {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c8600c3c8b8eb535b() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_e0e5a386 {
C0,
C1(Tstrata_storage_api_generation_Generation),
}
#[derive(Clone)]
pub struct Tstd_Option_e0e5a386 { pub v: Arc<__nm_Tstd_Option_e0e5a386> }

impl Tstd_Option_e0e5a386 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c63f5e9cd3cf54919() }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_14e28803 {
pub f_0: Tstrata_storage_api_audit_chain_AuditChainReport,
pub f_1: Tstd_Option_f6b598a7,
}

impl Tstd_Tuple2_14e28803 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_14e28803 { f_0: Tstrata_storage_api_audit_chain_AuditChainReport { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) }, f_4: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_5: 0u8 }, f_1: Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_AuditEntry {
pub f_0: i64,
pub f_1: Arc<String>,
pub f_2: Arc<String>,
pub f_3: Arc<String>,
pub f_4: Arc<String>,
}

impl Tstrata_storage_api_AuditEntry {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_AuditEntry { f_0: 0i64, f_1: Arc::new(String::new()), f_2: Arc::new(String::new()), f_3: Arc::new(String::new()), f_4: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_ExecuteError {
C0(Tstrata_types_DomainError),
C1(Tstrata_storage_api_StoreError),
}
#[derive(Clone)]
pub struct Tstrata_storage_api_ExecuteError { pub v: Arc<__nm_Tstrata_storage_api_ExecuteError> }

impl Tstrata_storage_api_ExecuteError {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_ExecuteError { v: Arc::new(__nm_Tstrata_storage_api_ExecuteError::C0(Tstrata_types_DomainError { f_0: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) }, f_1: Arc::new(String::new()), f_2: Arc::new(Vec::new()), f_3: Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) } })) } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_PrincipalRemoval {
pub f_0: u64,
pub f_1: u64,
pub f_2: u64,
pub f_3: u64,
pub f_4: u64,
pub f_5: u64,
pub f_6: u64,
pub f_7: u64,
pub f_8: u64,
pub f_9: u64,
}

impl Tstrata_storage_api_PrincipalRemoval {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_PrincipalRemoval { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: 0u64, f_4: 0u64, f_5: 0u64, f_6: 0u64, f_7: 0u64, f_8: 0u64, f_9: 0u64 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_StoreError {
C0(Tstd_Option_41bef1c5, Tstd_Option_41bef1c5, Tstd_Option_e0e5a386),
C1(Arc<String>),
C2(Arc<String>),
C3(Arc<String>),
C4(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_storage_api_StoreError { pub v: Arc<__nm_Tstrata_storage_api_StoreError> }

impl Tstrata_storage_api_StoreError {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_StoreError { v: Arc::new(__nm_Tstrata_storage_api_StoreError::C0(Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, Tstd_Option_e0e5a386 { v: Arc::new(__nm_Tstd_Option_e0e5a386::C0) })) } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_audit_chain_AuditAnchor {
pub f_0: u64,
pub f_1: Arc<String>,
pub f_2: i64,
}

impl Tstrata_storage_api_audit_chain_AuditAnchor {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_audit_chain_AuditAnchor { f_0: 0u64, f_1: Arc::new(String::new()), f_2: 0i64 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_audit_chain_AuditChainReport {
pub f_0: u64,
pub f_1: u64,
pub f_2: u64,
pub f_3: Tstd_Option_f6b598a7,
pub f_4: Tstd_Option_ac72a09a,
pub f_5: u8,
}

impl Tstrata_storage_api_audit_chain_AuditChainReport {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_audit_chain_AuditChainReport { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) }, f_4: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_5: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_audit_chain_ChainedAuditEntry {
pub f_0: u64,
pub f_1: Tstrata_storage_api_AuditEntry,
pub f_2: Tstd_Option_ac72a09a,
}

impl Tstrata_storage_api_audit_chain_ChainedAuditEntry {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_audit_chain_ChainedAuditEntry { f_0: 0u64, f_1: Tstrata_storage_api_AuditEntry { f_0: 0i64, f_1: Arc::new(String::new()), f_2: Arc::new(String::new()), f_3: Arc::new(String::new()), f_4: Arc::new(String::new()) }, f_2: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_generation_Generation {
pub f_0: u128,
pub f_1: u64,
}

impl Tstrata_storage_api_generation_Generation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_generation_Generation { f_0: 0u128, f_1: 0u64 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_jobs_ExceptionKind {
C0,
C1,
C2,
C3,
}
#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_ExceptionKind { pub v: Arc<__nm_Tstrata_storage_api_jobs_ExceptionKind> }

impl Tstrata_storage_api_jobs_ExceptionKind {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_ca799df9b03b0820e() }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_jobs_JobState {
C0,
C1,
C2,
C3,
C4,
}
#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_JobState { pub v: Arc<__nm_Tstrata_storage_api_jobs_JobState> }

impl Tstrata_storage_api_jobs_JobState {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_cd211ed725571f6ce() }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_jobs_RunState {
C0,
C1,
C2,
C3,
C4,
C5,
C6,
}
#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_RunState { pub v: Arc<__nm_Tstrata_storage_api_jobs_RunState> }

impl Tstrata_storage_api_jobs_RunState {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c2a30fd3740517e28() }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_resident_HeldHeader {
pub f_0: Tstrata_storage_api_generation_Generation,
pub f_1: Arc<String>,
pub f_2: Tstrata_types_TenantSchema,
pub f_3: Tstd_Map_b4c7e4e8,
pub f_4: Tstd_Option_f1560149,
}

impl Tstrata_storage_api_resident_HeldHeader {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_resident_HeldHeader { f_0: Tstrata_storage_api_generation_Generation { f_0: 0u128, f_1: 0u64 }, f_1: Arc::new(String::new()), f_2: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_3: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_sealed_Token {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
pub f_2: Arc<String>,
}

impl Tstrata_storage_api_sealed_Token {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_sealed_Token { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: Arc::new(String::new()) } }
}

pub fn k_strata_storage_api_PrincipalRemoval_is_e_456cc326(mut a0: Tstrata_storage_api_PrincipalRemoval) -> u8 {
let mut t_0: u8;
let mut t_1: u8;
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut t_7: u8;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: u8;
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: u8;
let mut t_14: u8;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
t_0 = (((a0.f_0) == (0u64)) as u8);
t_1 = (((a0.f_1) == (0u64)) as u8);
t_2 = (((a0.f_2) == (0u64)) as u8);
t_3 = (((a0.f_3) == (0u64)) as u8);
t_4 = (((a0.f_4) == (0u64)) as u8);
t_5 = (((a0.f_5) == (0u64)) as u8);
t_6 = (((a0.f_6) == (0u64)) as u8);
t_7 = (((a0.f_7) == (0u64)) as u8);
t_8 = (((a0.f_8) == (0u64)) as u8);
t_9 = (((a0.f_9) == (0u64)) as u8);
t_10 = ((t_8) & (t_9));
t_11 = ((t_7) & (t_10));
t_12 = ((t_6) & (t_11));
t_13 = ((t_5) & (t_12));
t_14 = ((t_4) & (t_13));
t_15 = ((t_3) & (t_14));
t_16 = ((t_2) & (t_15));
t_17 = ((t_1) & (t_16));
return ((t_0) & (t_17));
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u(mut a0: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>, mut a1: Tstrata_storage_api_audit_chain_AuditAnchor) -> Tstd_Option_f6b598a7 {
let mut t_0: u64;
let mut t_2: u64;
let mut t_3: u64;
let mut x_9: u64;
let mut t_10: Tstd_Option_989b34ae;
let mut t_11: Tstd_Option_989b34ae;
let mut t_13: u64;
let mut t_14: u64;
let mut x_20: Tstd_Option_989b34ae;
let mut t_21: u8;
let mut r_62: Tstd_Option_f6b598a7;
t_0 = 0u64;
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.storage_api.audit_chain.anchor_break");
let mut t_1: Tstrata_storage_api_audit_chain_ChainedAuditEntry;
let mut r_8: u64;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
{ let __nm_s = t_1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_8 = t_0;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut t_6: u8;
let mut r_7: u64;
t_6 = (((t_0) < (t_1.f_0.clone())) as u8);
if (t_6) != 0 {
r_7 = t_1.f_0;
} else {
r_7 = t_0;
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
t_0 = r_8;
t_2 = (t_2).wrapping_add(1u64);
}
x_9 = t_0;
t_10 = __nm_cfc5efcda40ded5e9();
t_11 = t_10;
t_13 = 0u64;
t_14 = (a0.len() as u64);
'l_L_15: loop {
__nm_tick("strata.storage_api.audit_chain.anchor_break");
let mut t_12: Tstrata_storage_api_audit_chain_ChainedAuditEntry;
let mut r_19: Tstd_Option_989b34ae;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = a0[__nm_ix(t_13)].clone();
{ let __nm_s = t_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_989b34ae::C0 => {
let mut t_16: u8;
let mut r_17: Tstd_Option_989b34ae;
t_16 = (((t_12.f_0.clone()) == (a1.f_0.clone())) as u8);
if (t_16) != 0 {
r_17 = Tstd_Option_989b34ae { v: Arc::new(__nm_Tstd_Option_989b34ae::C1(t_12)) };
} else {
r_17 = __nm_cfc5efcda40ded5e9();
}
r_19 = r_17;
}
__nm_Tstd_Option_989b34ae::C1(__f0) => {
r_19 = t_11;
}
_ => {
__nm_trap();
}
}
}
t_11 = r_19;
t_13 = (t_13).wrapping_add(1u64);
}
x_20 = t_11;
t_21 = (((x_9) < (a1.f_0.clone())) as u8);
if (t_21) != 0 {
let mut t_22: u64;
let mut t_23: Big;
let mut t_24: Arc<String>;
let mut t_25: Big;
let mut t_26: Arc<String>;
let mut t_27: u64;
let mut t_28: Big;
let mut t_29: Arc<String>;
let mut t_30: Big;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Tstd_Tuple2_c305c835;
t_22 = (x_9).wrapping_add(1u64);
if ((((t_22) < (x_9)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.anchor_break", &*{"u64 overflow"});
} else {
}
t_23 = __nm_bofu(((x_9) as u128));
t_24 = __nm_bdec(t_23);
t_25 = __nm_bofu(((a1.f_0.clone()) as u128));
t_26 = __nm_bdec(t_25);
t_27 = (x_9).wrapping_add(1u64);
if ((((t_27) < (x_9)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.anchor_break", &*{"u64 overflow"});
} else {
}
t_28 = __nm_bofu(((t_27) as u128));
t_29 = __nm_bdec(t_28);
t_30 = __nm_bofu(((a1.f_0) as u128));
t_31 = __nm_bdec(t_30);
t_32 = __nm_cat(t_31, &*{" are lost"});
t_33 = __nm_cat(__nm_td204a35362e2c730(), &*{t_32});
t_34 = __nm_cat(t_29, &*{t_33});
t_35 = __nm_cat(__nm_t9c85dc0ca15ba1a8(), &*{t_34});
t_36 = __nm_cat(t_26, &*{t_35});
t_37 = __nm_cat(__nm_t0ae5442075cc9c47(), &*{t_36});
t_38 = __nm_cat(t_24, &*{t_37});
t_39 = __nm_cat(__nm_t29aaef0bfcb1b245(), &*{t_38});
t_40 = Tstd_Tuple2_c305c835 { f_0: t_22, f_1: t_39 };
r_62 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_40)) };
} else {
let mut r_61: Tstd_Option_f6b598a7;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_989b34ae::C0 => {
let mut t_41: Big;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Tstd_Tuple2_c305c835;
t_41 = __nm_bofu(((a1.f_0.clone()) as u128));
t_42 = __nm_bdec(t_41);
t_43 = __nm_cat(t_42, &*{" is not the line that was anchored"});
t_44 = __nm_cat(__nm_t1fa436871a926afa(), &*{t_43});
t_45 = Tstd_Tuple2_c305c835 { f_0: a1.f_0, f_1: t_44 };
r_61 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_45)) };
}
__nm_Tstd_Option_989b34ae::C1(__f0) => {
let mut v_46: Tstrata_storage_api_audit_chain_ChainedAuditEntry;
let mut r_60: Tstd_Option_f6b598a7;
v_46 = __f0;
{ let __nm_s = v_46.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_47: Big;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Tuple2_c305c835;
t_47 = __nm_bofu(((a1.f_0.clone()) as u128));
t_48 = __nm_bdec(t_47);
t_49 = __nm_cat(t_48, &*{" is not the line that was anchored"});
t_50 = __nm_cat(__nm_t1fa436871a926afa(), &*{t_49});
t_51 = Tstd_Tuple2_c305c835 { f_0: a1.f_0, f_1: t_50 };
r_60 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_51)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_52: Arc<String>;
let mut t_53: u8;
let mut r_59: Tstd_Option_f6b598a7;
v_52 = __f0;
t_53 = __nm_seq(&*{v_52}, &*{a1.f_1});
if (t_53) != 0 {
r_59 = __nm_c2a2c5a5f11fdd175();
} else {
let mut t_54: Big;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Tuple2_c305c835;
t_54 = __nm_bofu(((a1.f_0.clone()) as u128));
t_55 = __nm_bdec(t_54);
t_56 = __nm_cat(t_55, &*{" is not the line that was anchored"});
t_57 = __nm_cat(__nm_t1fa436871a926afa(), &*{t_56});
t_58 = Tstd_Tuple2_c305c835 { f_0: a1.f_0, f_1: t_57 };
r_59 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_58)) };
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
r_62 = r_61;
}
return r_62;
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f(mut a0: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>) -> Arc<dyn Fn(Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_4d7b0abf| -> Tstrata_storage_api_audit_chain_AuditChainReport { k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport>) };
}

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_ta86023dda24904a6())) };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54, k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54__nm_init)) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd, k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd__nm_init)) }

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0(mut cp_1: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>, mut a0: Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport {
let mut t_2: Big;
let mut t_3: u64;
let mut t_4: Tstd_Option_f6b598a7;
let mut t_5: Tstd_Option_ac72a09a;
let mut t_6: Tstrata_storage_api_audit_chain_AuditChainReport;
let mut t_7: Tstd_Option_f6b598a7;
let mut t_8: Tstd_Tuple2_14e28803;
let mut t_9: Tstd_Tuple2_14e28803;
let mut t_11: u64;
let mut t_12: u64;
let mut x_119: Tstd_Tuple2_14e28803;
let mut r_121: Tstd_Option_f6b598a7;
let mut x_122: Tstd_Option_f6b598a7;
let mut t_123: Tstd_Option_f6b598a7;
let mut r_125: Tstd_Option_f6b598a7;
let mut x_126: Tstd_Option_f6b598a7;
let mut t_127: Tstd_Option_f6b598a7;
let mut r_131: Tstd_Option_ac72a09a;
let mut x_132: Tstd_Option_ac72a09a;
let mut t_133: u64;
let mut t_134: u64;
let mut t_135: u64;
let mut r_137: u8;
t_2 = __nm_bofu((((cp_1.len() as u64)) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_2.clone())))) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 out of range"});
} else {
}
t_3 = ((__nm_btos(t_2)) as u64);
t_4 = __nm_c2a2c5a5f11fdd175();
t_5 = __nm_ce976b50b3a22bcf2();
t_6 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_3, f_1: 0u64, f_2: 0u64, f_3: t_4, f_4: t_5, f_5: 0u8 };
t_7 = __nm_c2a2c5a5f11fdd175();
t_8 = Tstd_Tuple2_14e28803 { f_0: t_6, f_1: t_7 };
t_9 = t_8;
t_11 = 0u64;
t_12 = (cp_1.len() as u64);
'l_L_13: loop {
__nm_tick("strata.storage_api.audit_chain.verify_audit_chain");
let mut t_10: Tstrata_storage_api_audit_chain_ChainedAuditEntry;
let mut t_14: Tstd_Option_f6b598a7;
let mut r_118: Tstd_Tuple2_14e28803;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = cp_1[__nm_ix(t_11)].clone();
t_14 = t_9.f_0.f_3.clone();
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
r_118 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0_o0(t_10, t_9);
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
r_118 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_118;
t_11 = (t_11).wrapping_add(1u64);
}
x_119 = t_9;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d7b0abf::C0 => {
r_121 = __nm_c2a2c5a5f11fdd175();
}
__nm_Tstd_Option_4d7b0abf::C1(__f0) => {
let mut v_120: Tstrata_storage_api_audit_chain_AuditAnchor;
v_120 = __f0;
r_121 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u(cp_1, v_120);
}
_ => {
__nm_trap();
}
}
}
x_122 = r_121;
t_123 = x_119.f_0.f_3.clone();
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
r_125 = x_122.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
r_125 = x_119.f_0.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
x_126 = r_125;
t_127 = x_119.f_0.f_3.clone();
{ let __nm_s = t_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
let mut r_129: Tstd_Option_ac72a09a;
{ let __nm_s = x_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
r_129 = x_119.f_0.f_4.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
r_129 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54();
}
_ => {
__nm_trap();
}
}
}
r_131 = r_129;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
r_131 = x_119.f_0.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
x_132 = r_131;
t_133 = x_119.f_0.f_0.clone();
t_134 = x_119.f_0.f_1.clone();
t_135 = x_119.f_0.f_2;
{ let __nm_s = x_126.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
r_137 = 1u8;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
r_137 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_133, f_1: t_134, f_2: t_135, f_3: x_126, f_4: x_132, f_5: r_137 };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0_o0(mut t_10: Tstrata_storage_api_audit_chain_ChainedAuditEntry, mut t_9: Tstd_Tuple2_14e28803) -> Tstd_Tuple2_14e28803 {
let mut r_116: Tstd_Tuple2_14e28803;
let mut r_118: Tstd_Tuple2_14e28803;
{ let __nm_s = t_10.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_116 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0_o1(t_9, t_10);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_33: Arc<String>;
v_33 = __f0.clone();
r_116 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0_o2(t_9, t_10, v_33);
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
return r_118;
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0_o1(mut t_9: Tstd_Tuple2_14e28803, mut t_10: Tstrata_storage_api_audit_chain_ChainedAuditEntry) -> Tstd_Tuple2_14e28803 {
let mut r_32: Tstd_Tuple2_14e28803;
let mut r_116: Tstd_Tuple2_14e28803;
{ let __nm_s = t_9.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
let mut t_15: u64;
let mut t_16: u64;
let mut t_17: u64;
let mut t_18: u64;
let mut t_19: Tstd_Option_f6b598a7;
let mut t_20: Tstd_Option_ac72a09a;
let mut t_21: u8;
let mut t_22: Tstrata_storage_api_audit_chain_AuditChainReport;
t_15 = t_9.f_0.f_0.clone();
t_16 = t_9.f_0.f_1.clone();
t_17 = (t_16).wrapping_add(1u64);
if ((((t_17) < (t_16)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 overflow"});
} else {
}
t_18 = t_9.f_0.f_2.clone();
t_19 = t_9.f_0.f_3.clone();
t_20 = t_9.f_0.f_4.clone();
t_21 = t_9.f_0.f_5;
t_22 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_15, f_1: t_17, f_2: t_18, f_3: t_19, f_4: t_20, f_5: t_21 };
r_32 = Tstd_Tuple2_14e28803 { f_0: t_22, f_1: t_9.f_1 };
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
let mut t_24: u64;
let mut t_25: u64;
let mut t_26: u64;
let mut t_27: Tstd_Tuple2_c305c835;
let mut t_28: Tstd_Option_f6b598a7;
let mut t_29: Tstd_Option_ac72a09a;
let mut t_30: u8;
let mut t_31: Tstrata_storage_api_audit_chain_AuditChainReport;
t_24 = t_9.f_0.f_0.clone();
t_25 = t_9.f_0.f_1.clone();
t_26 = t_9.f_0.f_2.clone();
t_27 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0, f_1: __nm_t00f0be3192317609() };
t_28 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_27)) };
t_29 = t_9.f_0.f_4.clone();
t_30 = t_9.f_0.f_5;
t_31 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_24, f_1: t_25, f_2: t_26, f_3: t_28, f_4: t_29, f_5: t_30 };
r_32 = Tstd_Tuple2_14e28803 { f_0: t_31, f_1: t_9.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_32;
return r_116;
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0_o2(mut t_9: Tstd_Tuple2_14e28803, mut t_10: Tstrata_storage_api_audit_chain_ChainedAuditEntry, mut v_33: Arc<String>) -> Tstd_Tuple2_14e28803 {
let mut r_115: Tstd_Tuple2_14e28803;
let mut r_116: Tstd_Tuple2_14e28803;
{ let __nm_s = t_9.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
let mut t_34: Arc<Vec<Big>>;
let mut t_35: Arc<String>;
let mut t_36: Arc<Vec<Big>>;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_Json;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<Vec<u8>>;
let mut t_45: Arc<String>;
let mut x_46: u8;
let mut r_65: Tstd_Tuple2_14e28803;
t_34 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd();
t_35 = k_std_unicode_encode_7dd1ca56(t_34);
t_36 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd();
t_37 = k_std_unicode_encode_7dd1ca56(t_36);
t_38 = k_strata_storage_api_json_AuditEntry_7008a706(t_10.f_1);
t_39 = k_strata_kernel_canon_canonical_json_57023ca2(t_38);
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = __nm_cat(__nm_t3776096e9733584b(), &*{t_40});
t_42 = __nm_cat(t_35, &*{t_41});
t_43 = __nm_cat(__nm_t5d54c172f6a02bea(), &*{t_42});
t_44 = k_std_str_bytes_33c0a508(t_43);
t_45 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_44);
x_46 = __nm_seq(&*{t_45}, &*{v_33.clone()});
if (x_46) != 0 {
let mut t_47: u64;
let mut t_48: u64;
let mut t_49: u64;
let mut t_50: u64;
let mut t_51: Tstd_Option_f6b598a7;
let mut t_52: Tstd_Option_ac72a09a;
let mut t_53: u8;
let mut t_54: Tstrata_storage_api_audit_chain_AuditChainReport;
let mut t_55: Tstd_Tuple2_c305c835;
let mut t_56: Tstd_Option_f6b598a7;
t_47 = t_9.f_0.f_0.clone();
t_48 = t_9.f_0.f_1.clone();
t_49 = t_9.f_0.f_2.clone();
t_50 = (t_49).wrapping_add(1u64);
if ((((t_50) < (t_49)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 overflow"});
} else {
}
t_51 = t_9.f_0.f_3.clone();
t_52 = t_9.f_0.f_4.clone();
t_53 = t_9.f_0.f_5;
t_54 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_47, f_1: t_48, f_2: t_50, f_3: t_51, f_4: t_52, f_5: t_53 };
t_55 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0, f_1: v_33 };
t_56 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_55)) };
r_65 = Tstd_Tuple2_14e28803 { f_0: t_54, f_1: t_56 };
} else {
let mut t_57: u64;
let mut t_58: u64;
let mut t_59: u64;
let mut t_60: Tstd_Tuple2_c305c835;
let mut t_61: Tstd_Option_f6b598a7;
let mut t_62: Tstd_Option_ac72a09a;
let mut t_63: u8;
let mut t_64: Tstrata_storage_api_audit_chain_AuditChainReport;
t_57 = t_9.f_0.f_0.clone();
t_58 = t_9.f_0.f_1.clone();
t_59 = t_9.f_0.f_2.clone();
t_60 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0, f_1: __nm_t2deeb874230058d3() };
t_61 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_60)) };
t_62 = t_9.f_0.f_4.clone();
t_63 = t_9.f_0.f_5;
t_64 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_57, f_1: t_58, f_2: t_59, f_3: t_61, f_4: t_62, f_5: t_63 };
r_65 = Tstd_Tuple2_14e28803 { f_0: t_64, f_1: t_9.f_1 };
}
r_115 = r_65;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
let mut v_66: Tstd_Tuple2_c305c835;
let mut t_67: u64;
let mut x_68: u64;
let mut t_69: u8;
let mut x_70: u8;
let mut r_114: Tstd_Tuple2_14e28803;
v_66 = __f0.clone();
t_67 = (v_66.f_0.clone()).wrapping_add(1u64);
if ((((t_67) < (v_66.f_0)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 overflow"});
} else {
}
x_68 = t_67;
t_69 = (((x_68) == (t_10.f_0.clone())) as u8);
x_70 = ((t_69) ^ (1u8));
if (x_70) != 0 {
let mut t_71: u64;
let mut t_72: u64;
let mut t_73: u64;
let mut t_74: Big;
let mut t_75: Arc<String>;
let mut t_76: u8;
let mut r_77: u64;
let mut t_78: Big;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstd_Tuple2_c305c835;
let mut t_85: Tstd_Option_f6b598a7;
let mut t_86: Tstd_Option_ac72a09a;
let mut t_87: u8;
let mut t_88: Tstrata_storage_api_audit_chain_AuditChainReport;
t_71 = t_9.f_0.f_0.clone();
t_72 = t_9.f_0.f_1.clone();
t_73 = t_9.f_0.f_2.clone();
t_74 = __nm_bofu(((x_68) as u128));
t_75 = __nm_bdec(t_74);
t_76 = (((0u64) < (t_10.f_0.clone())) as u8);
if (t_76) != 0 {
if ((((1u64) > (t_10.f_0.clone())) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 underflow"});
} else {
}
r_77 = (t_10.f_0.clone()).wrapping_sub(1u64);
} else {
r_77 = 0u64;
}
t_78 = __nm_bofu(((r_77) as u128));
t_79 = __nm_bdec(t_78);
t_80 = __nm_cat(t_79, &*{" are missing"});
t_81 = __nm_cat(__nm_td204a35362e2c730(), &*{t_80});
t_82 = __nm_cat(t_75, &*{t_81});
t_83 = __nm_cat(__nm_t417daba23200927e(), &*{t_82});
t_84 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0, f_1: t_83 };
t_85 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_84)) };
t_86 = t_9.f_0.f_4.clone();
t_87 = t_9.f_0.f_5;
t_88 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_71, f_1: t_72, f_2: t_73, f_3: t_85, f_4: t_86, f_5: t_87 };
r_114 = Tstd_Tuple2_14e28803 { f_0: t_88, f_1: t_9.f_1 };
} else {
let mut t_89: Arc<Vec<Big>>;
let mut t_90: Arc<String>;
let mut t_91: Arc<Vec<Big>>;
let mut t_92: Arc<String>;
let mut t_93: Tstrata_types_Json;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<Vec<u8>>;
let mut t_100: Arc<String>;
let mut x_101: u8;
let mut t_102: u64;
let mut t_103: u64;
let mut r_106: u64;
let mut r_108: Tstd_Option_f6b598a7;
let mut t_109: Tstd_Option_ac72a09a;
let mut t_110: u8;
let mut t_111: Tstrata_storage_api_audit_chain_AuditChainReport;
let mut r_113: Tstd_Option_f6b598a7;
t_89 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd();
t_90 = k_std_unicode_encode_7dd1ca56(t_89);
t_91 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd();
t_92 = k_std_unicode_encode_7dd1ca56(t_91);
t_93 = k_strata_storage_api_json_AuditEntry_7008a706(t_10.f_1);
t_94 = k_strata_kernel_canon_canonical_json_57023ca2(t_93);
t_95 = __nm_cat(t_92, &*{t_94});
t_96 = __nm_cat(v_66.f_1, &*{t_95});
t_97 = __nm_cat(t_90, &*{t_96});
t_98 = __nm_cat(__nm_t5d54c172f6a02bea(), &*{t_97});
t_99 = k_std_str_bytes_33c0a508(t_98);
t_100 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_99);
x_101 = __nm_seq(&*{t_100}, &*{v_33.clone()});
t_102 = t_9.f_0.f_0.clone();
t_103 = t_9.f_0.f_1.clone();
if (x_101) != 0 {
let mut t_104: u64;
let mut t_105: u64;
t_104 = t_9.f_0.f_2.clone();
t_105 = (t_104).wrapping_add(1u64);
if ((((t_105) < (t_104)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 overflow"});
} else {
}
r_106 = t_105;
} else {
r_106 = t_9.f_0.f_2.clone();
}
if (x_101) != 0 {
r_108 = t_9.f_0.f_3.clone();
} else {
let mut t_107: Tstd_Tuple2_c305c835;
t_107 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0.clone(), f_1: __nm_t2deeb874230058d3() };
r_108 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_107)) };
}
t_109 = t_9.f_0.f_4.clone();
t_110 = t_9.f_0.f_5;
t_111 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_102, f_1: t_103, f_2: r_106, f_3: r_108, f_4: t_109, f_5: t_110 };
if (x_101) != 0 {
let mut t_112: Tstd_Tuple2_c305c835;
t_112 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0, f_1: v_33 };
r_113 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_112)) };
} else {
r_113 = t_9.f_1;
}
r_114 = Tstd_Tuple2_14e28803 { f_0: t_111, f_1: r_113 };
}
r_115 = r_114;
}
_ => {
__nm_trap();
}
}
}
r_116 = r_115;
return r_116;
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u(mut a0: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>, mut a1: Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport {
let mut t_0: Big;
let mut t_1: u64;
let mut t_2: Tstd_Option_f6b598a7;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_4: Tstrata_storage_api_audit_chain_AuditChainReport;
let mut t_5: Tstd_Option_f6b598a7;
let mut t_6: Tstd_Tuple2_14e28803;
let mut t_7: Tstd_Tuple2_14e28803;
let mut t_9: u64;
let mut t_10: u64;
let mut x_117: Tstd_Tuple2_14e28803;
let mut r_119: Tstd_Option_f6b598a7;
let mut x_120: Tstd_Option_f6b598a7;
let mut t_121: Tstd_Option_f6b598a7;
let mut r_123: Tstd_Option_f6b598a7;
let mut x_124: Tstd_Option_f6b598a7;
let mut t_125: Tstd_Option_f6b598a7;
let mut r_129: Tstd_Option_ac72a09a;
let mut x_130: Tstd_Option_ac72a09a;
let mut t_131: u64;
let mut t_132: u64;
let mut t_133: u64;
let mut r_135: u8;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_0.clone())))) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 out of range"});
} else {
}
t_1 = ((__nm_btos(t_0)) as u64);
t_2 = __nm_c2a2c5a5f11fdd175();
t_3 = __nm_ce976b50b3a22bcf2();
t_4 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_1, f_1: 0u64, f_2: 0u64, f_3: t_2, f_4: t_3, f_5: 0u8 };
t_5 = __nm_c2a2c5a5f11fdd175();
t_6 = Tstd_Tuple2_14e28803 { f_0: t_4, f_1: t_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (a0.len() as u64);
'l_L_11: loop {
__nm_tick("strata.storage_api.audit_chain.verify_audit_chain");
let mut t_8: Tstrata_storage_api_audit_chain_ChainedAuditEntry;
let mut t_12: Tstd_Option_f6b598a7;
let mut r_116: Tstd_Tuple2_14e28803;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a0[__nm_ix(t_9)].clone();
t_12 = t_7.f_0.f_3.clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
r_116 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_o0(t_8, t_7);
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
r_116 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_116;
t_9 = (t_9).wrapping_add(1u64);
}
x_117 = t_7;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d7b0abf::C0 => {
r_119 = __nm_c2a2c5a5f11fdd175();
}
__nm_Tstd_Option_4d7b0abf::C1(__f0) => {
let mut v_118: Tstrata_storage_api_audit_chain_AuditAnchor;
v_118 = __f0;
r_119 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u(a0, v_118);
}
_ => {
__nm_trap();
}
}
}
x_120 = r_119;
t_121 = x_117.f_0.f_3.clone();
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
r_123 = x_120.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
r_123 = x_117.f_0.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
x_124 = r_123;
t_125 = x_117.f_0.f_3.clone();
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
let mut r_127: Tstd_Option_ac72a09a;
{ let __nm_s = x_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
r_127 = x_117.f_0.f_4.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
r_127 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4();
}
_ => {
__nm_trap();
}
}
}
r_129 = r_127;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
r_129 = x_117.f_0.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
x_130 = r_129;
t_131 = x_117.f_0.f_0.clone();
t_132 = x_117.f_0.f_1.clone();
t_133 = x_117.f_0.f_2;
{ let __nm_s = x_124.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
r_135 = 1u8;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
r_135 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_131, f_1: t_132, f_2: t_133, f_3: x_124, f_4: x_130, f_5: r_135 };
}

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a, k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a__nm_init)) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_ta86023dda24904a6())) };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4, k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4__nm_init)) }

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_o0(mut t_8: Tstrata_storage_api_audit_chain_ChainedAuditEntry, mut t_7: Tstd_Tuple2_14e28803) -> Tstd_Tuple2_14e28803 {
let mut r_114: Tstd_Tuple2_14e28803;
let mut r_116: Tstd_Tuple2_14e28803;
{ let __nm_s = t_8.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_114 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_o1(t_7, t_8);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0.clone();
r_114 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_o2(t_7, t_8, v_31);
}
_ => {
__nm_trap();
}
}
}
r_116 = r_114;
return r_116;
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_o1(mut t_7: Tstd_Tuple2_14e28803, mut t_8: Tstrata_storage_api_audit_chain_ChainedAuditEntry) -> Tstd_Tuple2_14e28803 {
let mut r_30: Tstd_Tuple2_14e28803;
let mut r_114: Tstd_Tuple2_14e28803;
{ let __nm_s = t_7.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
let mut t_13: u64;
let mut t_14: u64;
let mut t_15: u64;
let mut t_16: u64;
let mut t_17: Tstd_Option_f6b598a7;
let mut t_18: Tstd_Option_ac72a09a;
let mut t_19: u8;
let mut t_20: Tstrata_storage_api_audit_chain_AuditChainReport;
t_13 = t_7.f_0.f_0.clone();
t_14 = t_7.f_0.f_1.clone();
t_15 = (t_14).wrapping_add(1u64);
if ((((t_15) < (t_14)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 overflow"});
} else {
}
t_16 = t_7.f_0.f_2.clone();
t_17 = t_7.f_0.f_3.clone();
t_18 = t_7.f_0.f_4.clone();
t_19 = t_7.f_0.f_5;
t_20 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_13, f_1: t_15, f_2: t_16, f_3: t_17, f_4: t_18, f_5: t_19 };
r_30 = Tstd_Tuple2_14e28803 { f_0: t_20, f_1: t_7.f_1 };
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
let mut t_22: u64;
let mut t_23: u64;
let mut t_24: u64;
let mut t_25: Tstd_Tuple2_c305c835;
let mut t_26: Tstd_Option_f6b598a7;
let mut t_27: Tstd_Option_ac72a09a;
let mut t_28: u8;
let mut t_29: Tstrata_storage_api_audit_chain_AuditChainReport;
t_22 = t_7.f_0.f_0.clone();
t_23 = t_7.f_0.f_1.clone();
t_24 = t_7.f_0.f_2.clone();
t_25 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0, f_1: __nm_t00f0be3192317609() };
t_26 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_25)) };
t_27 = t_7.f_0.f_4.clone();
t_28 = t_7.f_0.f_5;
t_29 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_22, f_1: t_23, f_2: t_24, f_3: t_26, f_4: t_27, f_5: t_28 };
r_30 = Tstd_Tuple2_14e28803 { f_0: t_29, f_1: t_7.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_30;
return r_114;
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_o2(mut t_7: Tstd_Tuple2_14e28803, mut t_8: Tstrata_storage_api_audit_chain_ChainedAuditEntry, mut v_31: Arc<String>) -> Tstd_Tuple2_14e28803 {
let mut r_113: Tstd_Tuple2_14e28803;
let mut r_114: Tstd_Tuple2_14e28803;
{ let __nm_s = t_7.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
let mut t_32: Arc<Vec<Big>>;
let mut t_33: Arc<String>;
let mut t_34: Arc<Vec<Big>>;
let mut t_35: Arc<String>;
let mut t_36: Tstrata_types_Json;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<Vec<u8>>;
let mut t_43: Arc<String>;
let mut x_44: u8;
let mut r_63: Tstd_Tuple2_14e28803;
t_32 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a();
t_33 = k_std_unicode_encode_7dd1ca56(t_32);
t_34 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a();
t_35 = k_std_unicode_encode_7dd1ca56(t_34);
t_36 = k_strata_storage_api_json_AuditEntry_7008a706(t_8.f_1);
t_37 = k_strata_kernel_canon_canonical_json_57023ca2(t_36);
t_38 = __nm_cat(t_35, &*{t_37});
t_39 = __nm_cat(__nm_t3776096e9733584b(), &*{t_38});
t_40 = __nm_cat(t_33, &*{t_39});
t_41 = __nm_cat(__nm_t5d54c172f6a02bea(), &*{t_40});
t_42 = k_std_str_bytes_33c0a508(t_41);
t_43 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_42);
x_44 = __nm_seq(&*{t_43}, &*{v_31.clone()});
if (x_44) != 0 {
let mut t_45: u64;
let mut t_46: u64;
let mut t_47: u64;
let mut t_48: u64;
let mut t_49: Tstd_Option_f6b598a7;
let mut t_50: Tstd_Option_ac72a09a;
let mut t_51: u8;
let mut t_52: Tstrata_storage_api_audit_chain_AuditChainReport;
let mut t_53: Tstd_Tuple2_c305c835;
let mut t_54: Tstd_Option_f6b598a7;
t_45 = t_7.f_0.f_0.clone();
t_46 = t_7.f_0.f_1.clone();
t_47 = t_7.f_0.f_2.clone();
t_48 = (t_47).wrapping_add(1u64);
if ((((t_48) < (t_47)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 overflow"});
} else {
}
t_49 = t_7.f_0.f_3.clone();
t_50 = t_7.f_0.f_4.clone();
t_51 = t_7.f_0.f_5;
t_52 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_45, f_1: t_46, f_2: t_48, f_3: t_49, f_4: t_50, f_5: t_51 };
t_53 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0, f_1: v_31 };
t_54 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_53)) };
r_63 = Tstd_Tuple2_14e28803 { f_0: t_52, f_1: t_54 };
} else {
let mut t_55: u64;
let mut t_56: u64;
let mut t_57: u64;
let mut t_58: Tstd_Tuple2_c305c835;
let mut t_59: Tstd_Option_f6b598a7;
let mut t_60: Tstd_Option_ac72a09a;
let mut t_61: u8;
let mut t_62: Tstrata_storage_api_audit_chain_AuditChainReport;
t_55 = t_7.f_0.f_0.clone();
t_56 = t_7.f_0.f_1.clone();
t_57 = t_7.f_0.f_2.clone();
t_58 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0, f_1: __nm_t2deeb874230058d3() };
t_59 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_58)) };
t_60 = t_7.f_0.f_4.clone();
t_61 = t_7.f_0.f_5;
t_62 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_55, f_1: t_56, f_2: t_57, f_3: t_59, f_4: t_60, f_5: t_61 };
r_63 = Tstd_Tuple2_14e28803 { f_0: t_62, f_1: t_7.f_1 };
}
r_113 = r_63;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
let mut v_64: Tstd_Tuple2_c305c835;
let mut t_65: u64;
let mut x_66: u64;
let mut t_67: u8;
let mut x_68: u8;
let mut r_112: Tstd_Tuple2_14e28803;
v_64 = __f0.clone();
t_65 = (v_64.f_0.clone()).wrapping_add(1u64);
if ((((t_65) < (v_64.f_0)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 overflow"});
} else {
}
x_66 = t_65;
t_67 = (((x_66) == (t_8.f_0.clone())) as u8);
x_68 = ((t_67) ^ (1u8));
if (x_68) != 0 {
let mut t_69: u64;
let mut t_70: u64;
let mut t_71: u64;
let mut t_72: Big;
let mut t_73: Arc<String>;
let mut t_74: u8;
let mut r_75: u64;
let mut t_76: Big;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstd_Tuple2_c305c835;
let mut t_83: Tstd_Option_f6b598a7;
let mut t_84: Tstd_Option_ac72a09a;
let mut t_85: u8;
let mut t_86: Tstrata_storage_api_audit_chain_AuditChainReport;
t_69 = t_7.f_0.f_0.clone();
t_70 = t_7.f_0.f_1.clone();
t_71 = t_7.f_0.f_2.clone();
t_72 = __nm_bofu(((x_66) as u128));
t_73 = __nm_bdec(t_72);
t_74 = (((0u64) < (t_8.f_0.clone())) as u8);
if (t_74) != 0 {
if ((((1u64) > (t_8.f_0.clone())) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 underflow"});
} else {
}
r_75 = (t_8.f_0.clone()).wrapping_sub(1u64);
} else {
r_75 = 0u64;
}
t_76 = __nm_bofu(((r_75) as u128));
t_77 = __nm_bdec(t_76);
t_78 = __nm_cat(t_77, &*{" are missing"});
t_79 = __nm_cat(__nm_td204a35362e2c730(), &*{t_78});
t_80 = __nm_cat(t_73, &*{t_79});
t_81 = __nm_cat(__nm_t417daba23200927e(), &*{t_80});
t_82 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0, f_1: t_81 };
t_83 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_82)) };
t_84 = t_7.f_0.f_4.clone();
t_85 = t_7.f_0.f_5;
t_86 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_69, f_1: t_70, f_2: t_71, f_3: t_83, f_4: t_84, f_5: t_85 };
r_112 = Tstd_Tuple2_14e28803 { f_0: t_86, f_1: t_7.f_1 };
} else {
let mut t_87: Arc<Vec<Big>>;
let mut t_88: Arc<String>;
let mut t_89: Arc<Vec<Big>>;
let mut t_90: Arc<String>;
let mut t_91: Tstrata_types_Json;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<Vec<u8>>;
let mut t_98: Arc<String>;
let mut x_99: u8;
let mut t_100: u64;
let mut t_101: u64;
let mut r_104: u64;
let mut r_106: Tstd_Option_f6b598a7;
let mut t_107: Tstd_Option_ac72a09a;
let mut t_108: u8;
let mut t_109: Tstrata_storage_api_audit_chain_AuditChainReport;
let mut r_111: Tstd_Option_f6b598a7;
t_87 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a();
t_88 = k_std_unicode_encode_7dd1ca56(t_87);
t_89 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a();
t_90 = k_std_unicode_encode_7dd1ca56(t_89);
t_91 = k_strata_storage_api_json_AuditEntry_7008a706(t_8.f_1);
t_92 = k_strata_kernel_canon_canonical_json_57023ca2(t_91);
t_93 = __nm_cat(t_90, &*{t_92});
t_94 = __nm_cat(v_64.f_1, &*{t_93});
t_95 = __nm_cat(t_88, &*{t_94});
t_96 = __nm_cat(__nm_t5d54c172f6a02bea(), &*{t_95});
t_97 = k_std_str_bytes_33c0a508(t_96);
t_98 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_97);
x_99 = __nm_seq(&*{t_98}, &*{v_31.clone()});
t_100 = t_7.f_0.f_0.clone();
t_101 = t_7.f_0.f_1.clone();
if (x_99) != 0 {
let mut t_102: u64;
let mut t_103: u64;
t_102 = t_7.f_0.f_2.clone();
t_103 = (t_102).wrapping_add(1u64);
if ((((t_103) < (t_102)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{"u64 overflow"});
} else {
}
r_104 = t_103;
} else {
r_104 = t_7.f_0.f_2.clone();
}
if (x_99) != 0 {
r_106 = t_7.f_0.f_3.clone();
} else {
let mut t_105: Tstd_Tuple2_c305c835;
t_105 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0.clone(), f_1: __nm_t2deeb874230058d3() };
r_106 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_105)) };
}
t_107 = t_7.f_0.f_4.clone();
t_108 = t_7.f_0.f_5;
t_109 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_100, f_1: t_101, f_2: r_104, f_3: r_106, f_4: t_107, f_5: t_108 };
if (x_99) != 0 {
let mut t_110: Tstd_Tuple2_c305c835;
t_110 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0, f_1: v_31 };
r_111 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_110)) };
} else {
r_111 = t_7.f_1;
}
r_112 = Tstd_Tuple2_14e28803 { f_0: t_109, f_1: r_111 };
}
r_113 = r_112;
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
return r_114;
}

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c, mut a4: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
let mut x_0: Tstrata_types_Result_65680078;
let mut r_12: Tstd_Tuple2_4db8d1a6;
x_0 = k_strata_kernel_read_read_with_stats_08389071_u(a0.clone(), a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = x_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_65680078::C0(__f0) => {
r_12 = Tstd_Tuple2_4db8d1a6 { f_0: x_0, f_1: a4 };
}
__nm_Tstrata_types_Result_65680078::C1(__f0) => {
let mut v_2: Tstrata_types_DomainError;
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: u8;
let mut r_11: Tstd_Tuple2_4db8d1a6;
v_2 = __f0.clone();
t_3 = __nm_c565af3e4c61071da();
t_4 = k_strata_types_ErrorKind_eq_2f326402_u(v_2.f_0, t_3);
if (t_4) != 0 {
let mut t_5: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>>;
let mut r_9: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>>;
t_5 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u(a0, a1, a2, a3);
t_6 = k_std_array_concat_9cd32787_u(a4, t_5);
{ let __nm_s = v_2.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_9 = k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a();
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_7: Tstrata_types_StateNeed;
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>>;
v_7 = __f0;
t_8 = k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a();
r_9 = { let mut __t = t_8; let __v = v_7; __nm_push("strata.storage_api.covering.read_asking_with_stats", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_10 = k_std_array_concat_9cd32787_u(t_6, r_9);
r_11 = Tstd_Tuple2_4db8d1a6 { f_0: x_0, f_1: t_10 };
} else {
r_11 = Tstd_Tuple2_4db8d1a6 { f_0: x_0, f_1: a4 };
}
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

fn k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a() -> Arc<Vec<Tstrata_types_StateNeed>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a, k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a__nm_init)) }

pub fn k_strata_storage_api_covering_read_asking_b5dea699(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>> { k_strata_storage_api_covering_read_asking_b5dea699_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>>) };
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_l_0(mut cp_9: Tstrata_types_State, mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6> { k_strata_storage_api_covering_read_asking_b5dea699_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>) };
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_l_1(mut cp_7: Tstrata_types_State, mut cp_8: Tstrata_types_ReadRequest, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6> {
return { let __c0 = cp_7; let __c1 = cp_8; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_StateNeed>>| -> Tstd_Tuple2_4db8d1a6 { k_strata_storage_api_covering_read_asking_b5dea699_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>) };
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_l_2(mut cp_3: Tstrata_types_State, mut cp_4: Tstrata_types_ReadRequest, mut cp_5: Tstrata_types_Context, mut a0: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
let mut t_6: Tstd_Option_bb81b09c;
t_6 = __nm_c2204d3ecf77bfbc6();
return k_strata_storage_api_covering_read_asking__33d0a9c5_u(cp_3, cp_4, cp_5, t_6, a0);
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
let mut t_0: Tstd_Option_bb81b09c;
t_0 = __nm_c2204d3ecf77bfbc6();
return k_strata_storage_api_covering_read_asking__33d0a9c5_u(a0, a1, a2, t_0, a3);
}

pub fn k_strata_storage_api_generation_Generation_cf74b15c(mut a0: Tstrata_storage_api_generation_Generation) -> Arc<String> {
let mut x_0: Big;
let mut t_1: Big;
let mut t_16: Arc<dyn Fn(Big) -> Big>;
let mut t_17: Arc<Vec<Big>>;
x_0 = __nm_bofu(((a0.f_0) as u128));
t_1 = Big::S(32i64);
t_16 = { let __c0 = x_0; (Arc::new(move |_a0: Big| -> Big { k_strata_storage_api_generation_Generation_cf74b15c_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Big>) };
t_17 = k_std_array_tabulate_29d1614a_u(t_1, t_16);
return k_std_unicode_encode_7dd1ca56(t_17);
}

pub fn k_strata_storage_api_generation_Generation_cf74b15c_l_2(mut cp_3: Big, mut a0: Big) -> Big {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut x_8: Big;
let mut t_9: Big;
let mut x_10: Big;
let mut t_11: Big;
let mut t_12: u8;
let mut r_15: Big;
t_4 = Big::S(16i64);
t_5 = Big::S(31i64);
t_6 = __nm_bsub(t_5, a0);
t_7 = k_std_int_pow_4110ee14_u(t_4, t_6);
x_8 = k_std_int_div_floor_d732bf73_u(cp_3, t_7);
t_9 = Big::S(16i64);
x_10 = k_std_int_mod_floor_9270e5cf_u(x_8, t_9);
t_11 = Big::S(10i64);
t_12 = __nm_blt(x_10.clone(), t_11);
if (t_12) != 0 {
let mut t_13: Big;
t_13 = Big::S(48i64);
r_15 = __nm_badd(x_10, t_13);
} else {
let mut t_14: Big;
t_14 = Big::S(87i64);
r_15 = __nm_badd(x_10, t_14);
}
return r_15;
}

pub fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1(mut a0: Tstrata_storage_api_jobs_ExceptionKind) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_storage_api_jobs_ExceptionKind::C0 => {
r_0 = __nm_tee8b558a135a9ef7();
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C1 => {
r_0 = __nm_t848b31a0ed06d20b();
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C2 => {
r_0 = __nm_tfa1cbfd4f0c8a3b9();
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C3 => {
r_0 = __nm_t731b20ce9a75f433();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19(mut a0: Arc<String>) -> Tstd_Option_1758e262 {
let mut t_0: u8;
let mut r_7: Tstd_Option_1758e262;
t_0 = __nm_seq(&*{a0.clone()}, &*{"declined"});
if (t_0) != 0 {
r_7 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027();
} else {
let mut t_1: u8;
let mut r_6: Tstd_Option_1758e262;
t_1 = __nm_seq(&*{a0.clone()}, &*{"held"});
if (t_1) != 0 {
r_6 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302();
} else {
let mut t_2: u8;
let mut r_5: Tstd_Option_1758e262;
t_2 = __nm_seq(&*{a0.clone()}, &*{"parked"});
if (t_2) != 0 {
r_5 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26();
} else {
let mut t_3: u8;
let mut r_4: Tstd_Option_1758e262;
t_3 = __nm_seq(&*{a0}, &*{"dead-lettered"});
if (t_3) != 0 {
r_4 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082();
} else {
r_4 = __nm_c00f17f097e031b06();
}
r_5 = r_4;
}
r_6 = r_5;
}
r_7 = r_6;
}
return r_7;
}

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082__nm_init() -> Tstd_Option_1758e262 {
let mut t_0: Tstrata_storage_api_jobs_ExceptionKind;
t_0 = __nm_c6f03c68a5bee6093();
return Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082() -> Tstd_Option_1758e262 { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082, k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082__nm_init)) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26__nm_init() -> Tstd_Option_1758e262 {
let mut t_0: Tstrata_storage_api_jobs_ExceptionKind;
t_0 = __nm_ca25a9642b6530492();
return Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26() -> Tstd_Option_1758e262 { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26, k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26__nm_init)) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302__nm_init() -> Tstd_Option_1758e262 {
let mut t_0: Tstrata_storage_api_jobs_ExceptionKind;
t_0 = __nm_cb4bca52bd40d02c1();
return Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302() -> Tstd_Option_1758e262 { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302, k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302__nm_init)) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027__nm_init() -> Tstd_Option_1758e262 {
let mut t_0: Tstrata_storage_api_jobs_ExceptionKind;
t_0 = __nm_ca799df9b03b0820e();
return Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027() -> Tstd_Option_1758e262 { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027, k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027__nm_init)) }

pub fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9(mut a0: Tstrata_storage_api_jobs_JobState) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_storage_api_jobs_JobState::C0 => {
r_0 = __nm_t4d8d73747cd0ce6b();
}
__nm_Tstrata_storage_api_jobs_JobState::C1 => {
r_0 = __nm_t595e92b80d6ae356();
}
__nm_Tstrata_storage_api_jobs_JobState::C2 => {
r_0 = __nm_t692b263c19c0df88();
}
__nm_Tstrata_storage_api_jobs_JobState::C3 => {
r_0 = __nm_t06d1d5d15a9b1b98();
}
__nm_Tstrata_storage_api_jobs_JobState::C4 => {
r_0 = __nm_t48e9235e618180d9();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f(mut a0: Arc<String>) -> Tstd_Option_05a0cbd6 {
let mut t_0: u8;
let mut r_9: Tstd_Option_05a0cbd6;
t_0 = __nm_seq(&*{a0.clone()}, &*{"waiting"});
if (t_0) != 0 {
r_9 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec();
} else {
let mut t_1: u8;
let mut r_8: Tstd_Option_05a0cbd6;
t_1 = __nm_seq(&*{a0.clone()}, &*{"leased"});
if (t_1) != 0 {
r_8 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698();
} else {
let mut t_2: u8;
let mut r_7: Tstd_Option_05a0cbd6;
t_2 = __nm_seq(&*{a0.clone()}, &*{"completed"});
if (t_2) != 0 {
r_7 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144();
} else {
let mut t_3: u8;
let mut r_6: Tstd_Option_05a0cbd6;
t_3 = __nm_seq(&*{a0.clone()}, &*{"failed"});
if (t_3) != 0 {
r_6 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65();
} else {
let mut t_4: u8;
let mut r_5: Tstd_Option_05a0cbd6;
t_4 = __nm_seq(&*{a0}, &*{"cancelled"});
if (t_4) != 0 {
r_5 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b();
} else {
r_5 = __nm_c559b642e83f6aacc();
}
r_6 = r_5;
}
r_7 = r_6;
}
r_8 = r_7;
}
r_9 = r_8;
}
return r_9;
}

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65__nm_init() -> Tstd_Option_05a0cbd6 {
let mut t_0: Tstrata_storage_api_jobs_JobState;
t_0 = __nm_c3bf4f62f82770463();
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65() -> Tstd_Option_05a0cbd6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65, k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65__nm_init)) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec__nm_init() -> Tstd_Option_05a0cbd6 {
let mut t_0: Tstrata_storage_api_jobs_JobState;
t_0 = __nm_cd211ed725571f6ce();
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec() -> Tstd_Option_05a0cbd6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec, k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec__nm_init)) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698__nm_init() -> Tstd_Option_05a0cbd6 {
let mut t_0: Tstrata_storage_api_jobs_JobState;
t_0 = __nm_c17757804e274a2b0();
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698() -> Tstd_Option_05a0cbd6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698, k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698__nm_init)) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144__nm_init() -> Tstd_Option_05a0cbd6 {
let mut t_0: Tstrata_storage_api_jobs_JobState;
t_0 = __nm_c770d403ec74dab63();
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144() -> Tstd_Option_05a0cbd6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144, k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144__nm_init)) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b__nm_init() -> Tstd_Option_05a0cbd6 {
let mut t_0: Tstrata_storage_api_jobs_JobState;
t_0 = __nm_c93dae5df02689b5f();
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b() -> Tstd_Option_05a0cbd6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b, k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b__nm_init)) }

pub fn k_strata_storage_api_jobs_RunState_as_str_44d1b433(mut a0: Tstrata_storage_api_jobs_RunState) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_storage_api_jobs_RunState::C0 => {
r_0 = __nm_tcaaab689caf58aff();
}
__nm_Tstrata_storage_api_jobs_RunState::C1 => {
r_0 = __nm_t4d8d73747cd0ce6b();
}
__nm_Tstrata_storage_api_jobs_RunState::C2 => {
r_0 = __nm_t816ef16cb2c9bfec();
}
__nm_Tstrata_storage_api_jobs_RunState::C3 => {
r_0 = __nm_t33d00a698e6a3a8e();
}
__nm_Tstrata_storage_api_jobs_RunState::C4 => {
r_0 = __nm_t692b263c19c0df88();
}
__nm_Tstrata_storage_api_jobs_RunState::C5 => {
r_0 = __nm_t06d1d5d15a9b1b98();
}
__nm_Tstrata_storage_api_jobs_RunState::C6 => {
r_0 = __nm_t48e9235e618180d9();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a(mut a0: Arc<String>) -> Tstd_Option_ae842b6e {
let mut t_0: u8;
let mut r_13: Tstd_Option_ae842b6e;
t_0 = __nm_seq(&*{a0.clone()}, &*{"running"});
if (t_0) != 0 {
r_13 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c();
} else {
let mut t_1: u8;
let mut r_12: Tstd_Option_ae842b6e;
t_1 = __nm_seq(&*{a0.clone()}, &*{"waiting"});
if (t_1) != 0 {
r_12 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5();
} else {
let mut t_2: u8;
let mut r_11: Tstd_Option_ae842b6e;
t_2 = __nm_seq(&*{a0.clone()}, &*{"awaiting-approval"});
if (t_2) != 0 {
r_11 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1();
} else {
let mut t_3: u8;
let mut r_10: Tstd_Option_ae842b6e;
t_3 = __nm_seq(&*{a0.clone()}, &*{"compensating"});
if (t_3) != 0 {
r_10 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d();
} else {
let mut t_4: u8;
let mut r_9: Tstd_Option_ae842b6e;
t_4 = __nm_seq(&*{a0.clone()}, &*{"completed"});
if (t_4) != 0 {
r_9 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a();
} else {
let mut t_5: u8;
let mut r_8: Tstd_Option_ae842b6e;
t_5 = __nm_seq(&*{a0.clone()}, &*{"failed"});
if (t_5) != 0 {
r_8 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423();
} else {
let mut t_6: u8;
let mut r_7: Tstd_Option_ae842b6e;
t_6 = __nm_seq(&*{a0}, &*{"cancelled"});
if (t_6) != 0 {
r_7 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6();
} else {
r_7 = __nm_c8600c3c8b8eb535b();
}
r_8 = r_7;
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
r_12 = r_11;
}
r_13 = r_12;
}
return r_13;
}

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState;
t_0 = __nm_c9bcadb9c09413aff();
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423() -> Tstd_Option_ae842b6e { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423, k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423__nm_init)) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState;
t_0 = __nm_ceea1db4ce67f94e2();
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a() -> Tstd_Option_ae842b6e { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a, k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a__nm_init)) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState;
t_0 = __nm_c2a30fd3740517e28();
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c() -> Tstd_Option_ae842b6e { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c, k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c__nm_init)) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState;
t_0 = __nm_c33b86979123e39ff();
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1() -> Tstd_Option_ae842b6e { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1, k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1__nm_init)) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState;
t_0 = __nm_cfc36d44ac55569e3();
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d() -> Tstd_Option_ae842b6e { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d, k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d__nm_init)) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState;
t_0 = __nm_c25f1a624d5d2fc3f();
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6() -> Tstd_Option_ae842b6e { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6, k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6__nm_init)) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState;
t_0 = __nm_c3bb7ced1522e0905();
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5() -> Tstd_Option_ae842b6e { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5, k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5__nm_init)) }

pub fn k_strata_storage_api_json_AuditEntry_7008a706(mut a0: Tstrata_storage_api_AuditEntry) -> Tstrata_types_Json {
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
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstrata_types_Json;
let mut x_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Tstrata_types_Json;
let mut x_15: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_i64_7274323c(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_tc817a3adc1156a35(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_t08f0939b59186bba(), t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_9 = k_std_map_insert_a965dc39_u(t_7, x_6, __nm_t535a0f55f22eda60(), t_8);
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_12 = k_std_map_insert_a965dc39_u(t_10, x_9, __nm_tde3bb688a037fa19(), t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_str_a5e0b490(a0.f_4);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, __nm_t54690585a2e9b22d(), t_14);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
}

pub fn k_strata_storage_api_ledger_audit_KIND_24e505f9(mut a0: u8) -> Arc<String> {
return __nm_t966fa4e1958e7b48();
}

pub fn k_strata_storage_api_ledger_audit_VERIFICA_35fba551(mut a0: u8) -> Arc<String> {
return __nm_tc7f6cb6c89f433c9();
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f(mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>> { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>>>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_0(mut cp_70: Tstrata_types_Context, mut a0: Arc<String>) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>> {
return { let __c0 = cp_70; let __c1 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>> { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_1(mut cp_68: Tstrata_types_Context, mut cp_69: Arc<String>, mut a0: u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>> {
return { let __c0 = cp_68; let __c1 = cp_69; let __c2 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry> { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_2(mut cp_65: Tstrata_types_Context, mut cp_66: Arc<String>, mut cp_67: u64, mut a0: u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry> {
return { let __c0 = cp_65; let __c1 = cp_66; let __c2 = cp_67; let __c3 = a0; (Arc::new(move |_a0: Tstd_Option_b9ebf055| -> Tstrata_storage_api_AuditEntry { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_3(mut cp_4: Tstrata_types_Context, mut cp_15: Arc<String>, mut cp_18: u64, mut cp_23: u64, mut a0: Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry {
let mut x_5: Tstrata_types_Timestamp;
let mut x_6: Arc<String>;
let mut x_7: Tstrata_types_Principal;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Tstd_Map_3e2222ea;
let mut t_16: Tstrata_types_Json;
let mut t_17: Tstd_Map_3e2222ea;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_Json;
let mut t_22: Tstd_Map_3e2222ea;
let mut t_24: Big;
let mut t_25: Arc<String>;
let mut t_26: Tstrata_types_Json;
let mut t_27: Tstd_Map_3e2222ea;
let mut r_29: u8;
let mut t_30: u8;
let mut t_31: Tstrata_types_Json;
let mut t_32: Tstd_Map_3e2222ea;
let mut t_33: Tstrata_types_Json;
let mut t_34: Tstd_Map_3e2222ea;
let mut t_35: Big;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_Json;
let mut x_38: Tstd_Map_3e2222ea;
let mut r_54: Tstd_Map_3e2222ea;
let mut x_55: Tstd_Map_3e2222ea;
let mut r_59: Tstd_Map_3e2222ea;
let mut x_60: Tstd_Map_3e2222ea;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Tstrata_types_Json;
let mut t_64: Arc<String>;
x_5 = cp_4.f_3;
x_6 = cp_4.f_4;
x_7 = cp_4.f_1;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_std_map_empty_0cbb3f3c();
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(cp_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_13, t_14, __nm_t75419ae57e4af79c(), t_16);
t_19 = __nm_bofu(((cp_18) as u128));
t_20 = __nm_bdec(t_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_20)) };
t_22 = k_std_map_insert_a965dc39_u(t_12, t_17, __nm_t9646b25b8c9603dc(), t_21);
t_24 = __nm_bofu(((cp_23) as u128));
t_25 = __nm_bdec(t_24);
t_26 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_25)) };
t_27 = k_std_map_insert_a965dc39_u(t_11, t_22, __nm_t59f30889ddbd4961(), t_26);
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b9ebf055::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
r_29 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_30 = ((r_29) ^ (1u8));
t_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_30)) };
t_32 = k_std_map_insert_a965dc39_u(t_10, t_27, __nm_t3e8cffa892a341e0(), t_31);
t_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(x_6.clone())) };
t_34 = k_std_map_insert_a965dc39_u(t_9, t_32, __nm_tde3bb688a037fa19(), t_33);
t_35 = __nm_bofs(((x_5.f_0.clone()) as i128));
t_36 = __nm_bdec(t_35);
t_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_36)) };
x_38 = k_std_map_insert_a965dc39_u(t_8, t_34, __nm_tc817a3adc1156a35(), t_37);
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b9ebf055::C0 => {
r_54 = x_38;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
let mut v_39: Tstd_Tuple3_0ea3244b;
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Map_3e2222ea;
let mut t_45: Tstrata_types_Json;
let mut t_46: Tstd_Map_3e2222ea;
let mut t_47: Big;
let mut t_48: Arc<String>;
let mut t_49: Tstrata_types_Json;
let mut t_50: Tstd_Map_3e2222ea;
let mut t_51: Tstrata_types_Json;
let mut t_52: Tstd_Map_3e2222ea;
let mut t_53: Tstrata_types_Json;
v_39 = __f0;
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_empty_0cbb3f3c();
t_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_39.f_0)) };
t_46 = k_std_map_insert_a965dc39_u(t_43, t_44, __nm_tc02d3c6b0d7d1be1(), t_45);
t_47 = __nm_bofu(((v_39.f_1) as u128));
t_48 = __nm_bdec(t_47);
t_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_48)) };
t_50 = k_std_map_insert_a965dc39_u(t_42, t_46, __nm_tecdf1f8a66dae305(), t_49);
t_51 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_39.f_2)) };
t_52 = k_std_map_insert_a965dc39_u(t_41, t_50, __nm_t5bf621a2987534dd(), t_51);
t_53 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_52)) };
r_54 = k_std_map_insert_a965dc39_u(t_40, x_38, __nm_t99be85457d65deaa(), t_53);
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_56: Tstrata_types_PrincipalId;
let mut t_57: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_58: Tstrata_types_Json;
v_56 = __f0;
t_57 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_58 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_56.f_0)) };
r_59 = k_std_map_insert_a965dc39_u(t_57, x_55, __nm_t94cb3bd5203e294b(), t_58);
}
_ => {
r_59 = x_55;
}
}
}
x_60 = r_59;
t_61 = k_strata_storage_api_ledger_audit_KIND_24e505f9(0u8);
t_62 = k_strata_storage_api_ledger_audit_VERIFICA_35fba551(0u8);
t_63 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_60)) };
t_64 = k_strata_kernel_json_text_9f83c7e0(t_63);
return Tstrata_storage_api_AuditEntry { f_0: x_5.f_0, f_1: t_61, f_2: t_62, f_3: x_6, f_4: t_64 };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u(mut a0: Tstrata_types_Context, mut a1: Arc<String>, mut a2: u64, mut a3: u64, mut a4: Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry {
let mut x_0: Tstrata_types_Timestamp;
let mut x_1: Arc<String>;
let mut x_2: Tstrata_types_Principal;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Map_3e2222ea;
let mut t_10: Tstrata_types_Json;
let mut t_11: Tstd_Map_3e2222ea;
let mut t_12: Big;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_Json;
let mut t_15: Tstd_Map_3e2222ea;
let mut t_16: Big;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_Json;
let mut t_19: Tstd_Map_3e2222ea;
let mut r_21: u8;
let mut t_22: u8;
let mut t_23: Tstrata_types_Json;
let mut t_24: Tstd_Map_3e2222ea;
let mut t_25: Tstrata_types_Json;
let mut t_26: Tstd_Map_3e2222ea;
let mut t_27: Big;
let mut t_28: Arc<String>;
let mut t_29: Tstrata_types_Json;
let mut x_30: Tstd_Map_3e2222ea;
let mut r_46: Tstd_Map_3e2222ea;
let mut x_47: Tstd_Map_3e2222ea;
let mut r_51: Tstd_Map_3e2222ea;
let mut x_52: Tstd_Map_3e2222ea;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Tstrata_types_Json;
let mut t_56: Arc<String>;
x_0 = a0.f_3;
x_1 = a0.f_4;
x_2 = a0.f_1;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_empty_0cbb3f3c();
t_10 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1)) };
t_11 = k_std_map_insert_a965dc39_u(t_8, t_9, __nm_t75419ae57e4af79c(), t_10);
t_12 = __nm_bofu(((a2) as u128));
t_13 = __nm_bdec(t_12);
t_14 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_13)) };
t_15 = k_std_map_insert_a965dc39_u(t_7, t_11, __nm_t9646b25b8c9603dc(), t_14);
t_16 = __nm_bofu(((a3) as u128));
t_17 = __nm_bdec(t_16);
t_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_17)) };
t_19 = k_std_map_insert_a965dc39_u(t_6, t_15, __nm_t59f30889ddbd4961(), t_18);
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b9ebf055::C0 => {
r_21 = 0u8;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
r_21 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_22 = ((r_21) ^ (1u8));
t_23 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_22)) };
t_24 = k_std_map_insert_a965dc39_u(t_5, t_19, __nm_t3e8cffa892a341e0(), t_23);
t_25 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(x_1.clone())) };
t_26 = k_std_map_insert_a965dc39_u(t_4, t_24, __nm_tde3bb688a037fa19(), t_25);
t_27 = __nm_bofs(((x_0.f_0.clone()) as i128));
t_28 = __nm_bdec(t_27);
t_29 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_28)) };
x_30 = k_std_map_insert_a965dc39_u(t_3, t_26, __nm_tc817a3adc1156a35(), t_29);
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b9ebf055::C0 => {
r_46 = x_30;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
let mut v_31: Tstd_Tuple3_0ea3244b;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Tstd_Map_3e2222ea;
let mut t_37: Tstrata_types_Json;
let mut t_38: Tstd_Map_3e2222ea;
let mut t_39: Big;
let mut t_40: Arc<String>;
let mut t_41: Tstrata_types_Json;
let mut t_42: Tstd_Map_3e2222ea;
let mut t_43: Tstrata_types_Json;
let mut t_44: Tstd_Map_3e2222ea;
let mut t_45: Tstrata_types_Json;
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = k_std_map_empty_0cbb3f3c();
t_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_31.f_0)) };
t_38 = k_std_map_insert_a965dc39_u(t_35, t_36, __nm_tc02d3c6b0d7d1be1(), t_37);
t_39 = __nm_bofu(((v_31.f_1) as u128));
t_40 = __nm_bdec(t_39);
t_41 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_40)) };
t_42 = k_std_map_insert_a965dc39_u(t_34, t_38, __nm_tecdf1f8a66dae305(), t_41);
t_43 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_31.f_2)) };
t_44 = k_std_map_insert_a965dc39_u(t_33, t_42, __nm_t5bf621a2987534dd(), t_43);
t_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_44)) };
r_46 = k_std_map_insert_a965dc39_u(t_32, x_30, __nm_t99be85457d65deaa(), t_45);
}
_ => {
__nm_trap();
}
}
}
x_47 = r_46;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_48: Tstrata_types_PrincipalId;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Tstrata_types_Json;
v_48 = __f0;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_48.f_0)) };
r_51 = k_std_map_insert_a965dc39_u(t_49, x_47, __nm_t94cb3bd5203e294b(), t_50);
}
_ => {
r_51 = x_47;
}
}
}
x_52 = r_51;
t_53 = k_strata_storage_api_ledger_audit_KIND_24e505f9(0u8);
t_54 = k_strata_storage_api_ledger_audit_VERIFICA_35fba551(0u8);
t_55 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_52)) };
t_56 = k_strata_kernel_json_text_9f83c7e0(t_55);
return Tstrata_storage_api_AuditEntry { f_0: x_0.f_0, f_1: t_53, f_2: t_54, f_3: x_1, f_4: t_56 };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1(mut a0: Tstrata_storage_api_resident_HeldHeader) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>> { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>>>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_0(mut cp_16: Tstrata_storage_api_resident_HeldHeader, mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>> {
return { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>> { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_1(mut cp_14: Tstrata_storage_api_resident_HeldHeader, mut cp_15: Tstrata_types_TenantId, mut a0: Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState> { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_2(mut cp_11: Tstrata_storage_api_resident_HeldHeader, mut cp_12: Tstrata_types_TenantId, mut cp_13: Tstrata_types_StateRevision, mut a0: u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = cp_13; let __c3 = a0; (Arc::new(move |_a0: u64| -> Tstrata_types_TenantState { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_TenantState>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_3(mut cp_4: Tstrata_storage_api_resident_HeldHeader, mut cp_5: Tstrata_types_TenantId, mut cp_6: Tstrata_types_StateRevision, mut cp_7: u64, mut a0: u64) -> Tstrata_types_TenantState {
let mut t_8: Tstd_Map_4bb70482;
let mut t_9: Tstd_Option_7f437f1b;
let mut t_10: Tstd_Option_ac97cff9;
t_8 = k_std_map_empty_9d4dbf2a();
t_9 = __nm_cff15374f3fbfeda6();
t_10 = __nm_c6cc507d7b4f9504c();
return Tstrata_types_TenantState { f_0: cp_5, f_1: cp_4.f_1, f_2: cp_6, f_3: cp_7, f_4: a0, f_5: cp_4.f_2, f_6: cp_4.f_3, f_7: t_8, f_8: cp_4.f_4, f_9: t_9, f_10: t_10 };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u(mut a0: Tstrata_storage_api_resident_HeldHeader, mut a1: Tstrata_types_TenantId, mut a2: Tstrata_types_StateRevision, mut a3: u64, mut a4: u64) -> Tstrata_types_TenantState {
let mut t_0: Tstd_Map_4bb70482;
let mut t_1: Tstd_Option_7f437f1b;
let mut t_2: Tstd_Option_ac97cff9;
t_0 = k_std_map_empty_9d4dbf2a();
t_1 = __nm_cff15374f3fbfeda6();
t_2 = __nm_c6cc507d7b4f9504c();
return Tstrata_types_TenantState { f_0: a1, f_1: a0.f_1, f_2: a2, f_3: a3, f_4: a4, f_5: a0.f_2, f_6: a0.f_3, f_7: t_0, f_8: a0.f_4, f_9: t_1, f_10: t_2 };
}

pub fn k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(mut a0: u8) -> Arc<String> {
return __nm_t8ab24df8d3752913();
}

pub fn k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(mut a0: u8) -> Arc<String> {
return __nm_t68d8f66914d7996f();
}

pub fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce(mut a0: Tstrata_storage_api_sealed_Token) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<u32>>;
let mut t_1: Tstd_Tuple2_c0727e14;
let mut t_2: Tstd_Tuple2_c0727e14;
let mut t_4: u64;
let mut t_5: u64;
let mut t_17: u8;
let mut t_18: u8;
let mut r_19: Arc<Vec<Arc<String>>>;
t_0 = k_std_str_chars_34ebed42(a0.f_1);
t_1 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.storage_api.sealed.Token.blind_hashes");
let mut t_3: u32;
let mut t_7: u8;
let mut r_16: Tstd_Tuple2_c0727e14;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = (((t_3) == (44u32)) as u8);
if (t_7) != 0 {
let mut t_8: u8;
let mut t_9: u8;
let mut r_10: Arc<Vec<Arc<String>>>;
t_8 = __nm_seq(&*{t_2.f_1.clone()}, &*{""});
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
r_10 = { let mut __t = t_2.f_0; let __v = t_2.f_1; __nm_push("strata.storage_api.sealed.Token.blind_hashes", &mut __t, __v); __t };
} else {
r_10 = t_2.f_0;
}
r_16 = Tstd_Tuple2_c0727e14 { f_0: r_10, f_1: __nm_t3776096e9733584b() };
} else {
let mut t_11: Arc<Vec<Big>>;
let mut t_12: Big;
let mut t_13: Arc<Vec<Big>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
t_11 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb();
t_12 = k_std_char_code_b1b749bb(t_3);
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.storage_api.sealed.Token.blind_hashes", &mut __t, __v); __t };
t_14 = k_std_unicode_encode_7dd1ca56(t_13);
t_15 = __nm_cat(t_2.f_1, &*{t_14});
r_16 = Tstd_Tuple2_c0727e14 { f_0: t_2.f_0, f_1: t_15 };
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
t_17 = __nm_seq(&*{t_2.f_1.clone()}, &*{""});
t_18 = ((t_17) ^ (1u8));
if (t_18) != 0 {
r_19 = { let mut __t = t_2.f_0; let __v = t_2.f_1; __nm_push("strata.storage_api.sealed.Token.blind_hashes", &mut __t, __v); __t };
} else {
r_19 = t_2.f_0;
}
return r_19;
}

fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194__nm_init() -> Tstd_Tuple2_c0727e14 {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_c0727e14 { f_0: t_0, f_1: __nm_t3776096e9733584b() };
}

pub fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194() -> Tstd_Tuple2_c0727e14 { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194, k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194__nm_init)) }

fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb, k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb__nm_init)) }

pub fn k_strata_storage_api_sealed_blind_value_de578cf7(mut a0: Arc<String>) -> Tstrata_types_Value {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(0u8);
t_1 = __nm_cat(t_0, &*{a0});
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1)) };
}

pub fn k_strata_storage_api_sealed_index_values_a15a129f(mut a0: Tstrata_types_Value) -> Tstd_Option_1153bb03 {
let mut r_16: Tstd_Option_1153bb03;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_2: Arc<String>;
let mut t_3: Tstd_Option_5a6bc32e;
let mut r_12: Tstd_Option_1153bb03;
v_2 = __f0;
t_3 = k_strata_storage_api_sealed_parse_token_ca831549(v_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5a6bc32e::C0 => {
r_12 = __nm_c98c7ca382314218e();
}
__nm_Tstd_Option_5a6bc32e::C1(__f0) => {
let mut v_4: Tstrata_storage_api_sealed_Token;
let mut x_5: Arc<Vec<Arc<String>>>;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>;
let mut t_8: Arc<Vec<Tstrata_types_Value>>;
let mut t_9: u64;
let mut t_10: u64;
v_4 = __f0;
x_5 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce(v_4);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Value { k_strata_storage_api_sealed_index_values_a15a129f_l_6(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>) };
t_8 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_9 = 0u64;
t_10 = (x_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.storage_api.sealed.index_values");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(x_5[__nm_ix(t_9)].clone()); __nm_push("strata.storage_api.sealed.index_values", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
r_12 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_12;
}
_ => {
r_16 = __nm_c98c7ca382314218e();
}
}
}
return r_16;
}

pub fn k_strata_storage_api_sealed_index_values_a15a129f_l_6(mut a0: Arc<String>) -> Tstrata_types_Value {
return k_strata_storage_api_sealed_blind_value_de578cf7(a0);
}

pub fn k_strata_storage_api_sealed_parse_token_ca831549(mut a0: Arc<String>) -> Tstd_Option_5a6bc32e {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_50: Tstd_Option_5a6bc32e;
t_0 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), t_0);
if (t_1) != 0 {
let mut t_2: Arc<String>;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Arc<String>;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u64;
let mut x_10: Arc<String>;
let mut x_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut r_49: Tstd_Option_5a6bc32e;
t_2 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_3 = __nm_bofu(((__nm_sblen(&*{t_2})) as u128));
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_5 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_6 = __nm_bofu(((__nm_sblen(&*{t_5})) as u128));
t_7 = __nm_bsub(t_4, t_6);
t_8 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_8.clone(), t_3.clone()), t_7.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{"str.slice: range out of bounds"});
} else {
}
t_9 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(t_7.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_9)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{"str.slice: not on character boundaries"});
} else {
}
x_10 = __nm_sslice(&*{a0}, ((__nm_btos(t_3)) as u64), ((__nm_btos(t_7)) as u64));
x_11 = k_std_str_find_f01bda8b_u(x_10.clone(), __nm_t51426dc2863367d8());
t_12 = Big::S(0i64);
t_13 = __nm_blt(x_11.clone(), t_12);
if (t_13) != 0 {
r_49 = __nm_c3ad1787428ccb6fc();
} else {
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u64;
let mut x_22: Arc<String>;
let mut x_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut r_48: Tstd_Option_5a6bc32e;
t_14 = Big::S(1i64);
t_15 = __nm_badd(x_11.clone(), t_14);
t_16 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
t_17 = Big::S(1i64);
t_18 = __nm_badd(x_11.clone(), t_17);
t_19 = __nm_bsub(t_16, t_18);
t_20 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), t_15.clone())) | (__nm_blt(__nm_bsub(t_20.clone(), t_15.clone()), t_19.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{"str.slice: range out of bounds"});
} else {
}
t_21 = (((__nm_btos(t_15.clone())) as u64)).wrapping_add(((__nm_btos(t_19.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_15.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_21)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{"str.slice: not on character boundaries"});
} else {
}
x_22 = __nm_sslice(&*{x_10.clone()}, ((__nm_btos(t_15)) as u64), ((__nm_btos(t_19)) as u64));
x_23 = k_std_str_find_f01bda8b_u(x_22.clone(), __nm_t51426dc2863367d8());
t_24 = Big::S(0i64);
t_25 = __nm_blt(x_23.clone(), t_24);
if (t_25) != 0 {
r_48 = __nm_c3ad1787428ccb6fc();
} else {
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: u64;
let mut x_29: Arc<String>;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u64;
let mut x_33: Arc<String>;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: u64;
let mut x_42: Arc<String>;
let mut t_43: u8;
let mut t_44: u8;
let mut t_45: u8;
let mut r_47: Tstd_Option_5a6bc32e;
t_26 = Big::S(0i64);
t_27 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (((__nm_blt(x_11.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), t_26.clone())) | (__nm_blt(__nm_bsub(t_27.clone(), t_26.clone()), x_11.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{"str.slice: range out of bounds"});
} else {
}
t_28 = (((__nm_btos(t_26.clone())) as u64)).wrapping_add(((__nm_btos(x_11.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_26.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_28)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{"str.slice: not on character boundaries"});
} else {
}
x_29 = __nm_sslice(&*{x_10}, ((__nm_btos(t_26)) as u64), ((__nm_btos(x_11)) as u64));
t_30 = Big::S(0i64);
t_31 = __nm_bofu(((__nm_sblen(&*{x_22.clone()})) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(x_23.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), t_30.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), t_30.clone()), x_23.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{"str.slice: range out of bounds"});
} else {
}
t_32 = (((__nm_btos(t_30.clone())) as u64)).wrapping_add(((__nm_btos(x_23.clone())) as u64));
if ((((((__nm_sbound(&*{x_22.clone()}, ((__nm_btos(t_30.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_22.clone()}, t_32)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{"str.slice: not on character boundaries"});
} else {
}
x_33 = __nm_sslice(&*{x_22.clone()}, ((__nm_btos(t_30)) as u64), ((__nm_btos(x_23.clone())) as u64));
t_34 = Big::S(1i64);
t_35 = __nm_badd(x_23.clone(), t_34);
t_36 = __nm_bofu(((__nm_sblen(&*{x_22.clone()})) as u128));
t_37 = Big::S(1i64);
t_38 = __nm_badd(x_23, t_37);
t_39 = __nm_bsub(t_36, t_38);
t_40 = __nm_bofu(((__nm_sblen(&*{x_22.clone()})) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_35.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_35.clone()), t_39.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{"str.slice: range out of bounds"});
} else {
}
t_41 = (((__nm_btos(t_35.clone())) as u64)).wrapping_add(((__nm_btos(t_39.clone())) as u64));
if ((((((__nm_sbound(&*{x_22.clone()}, ((__nm_btos(t_35.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_22.clone()}, t_41)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{"str.slice: not on character boundaries"});
} else {
}
x_42 = __nm_sslice(&*{x_22}, ((__nm_btos(t_35)) as u64), ((__nm_btos(t_39)) as u64));
t_43 = __nm_seq(&*{x_29.clone()}, &*{""});
t_44 = __nm_seq(&*{x_42.clone()}, &*{""});
t_45 = ((t_43) | (t_44));
if (t_45) != 0 {
r_47 = __nm_c3ad1787428ccb6fc();
} else {
let mut t_46: Tstrata_storage_api_sealed_Token;
t_46 = Tstrata_storage_api_sealed_Token { f_0: x_29, f_1: x_33, f_2: x_42 };
r_47 = Tstd_Option_5a6bc32e { v: Arc::new(__nm_Tstd_Option_5a6bc32e::C1(t_46)) };
}
r_48 = r_47;
}
r_49 = r_48;
}
r_50 = r_49;
} else {
r_50 = __nm_c3ad1787428ccb6fc();
}
return r_50;
}

pub fn k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_storage_api_segment_jobs_day_star_0fcc8f6a(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: Big;
let mut t_1: i64;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: i64;
let mut t_5: i64;
let mut t_6: i64;
t_0 = __nm_bofs(((a0.f_0) as i128));
t_1 = k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(0u8);
t_2 = __nm_bofs(((t_1) as i128));
t_3 = k_std_int_div_euclid_e279a2e8_u(t_0, t_2);
if (((__nm_blt(t_3.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_3.clone())))) != 0 {
__nm_fail("strata.storage_api.segment_jobs.day_start", &*{"i64 out of range"});
} else {
}
t_4 = ((__nm_btos(t_3)) as i64);
t_5 = k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(0u8);
t_6 = (t_4).wrapping_mul(t_5);
return Tstrata_types_Timestamp { f_0: t_6 };
}

pub fn k_strata_storage_api_segment_jobs_next_day_d71adf15(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: Tstrata_types_Timestamp;
let mut t_1: i64;
let mut t_2: i64;
t_0 = k_strata_storage_api_segment_jobs_day_star_0fcc8f6a(a0);
t_1 = k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(0u8);
t_2 = (t_0.f_0).wrapping_add(t_1);
return Tstrata_types_Timestamp { f_0: t_2 };
}

pub fn k_strata_storage_api_writer_FENCED_6bdeae30(mut a0: u8) -> Arc<String> {
return __nm_t61ae847354062e3e();
}

pub fn k_strata_storage_api_writer_is_fenced_2cd687c1(mut a0: Tstrata_storage_api_ExecuteError) -> u8 {
let mut r_11: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_storage_api_ExecuteError::C0(__f0) => {
r_11 = 0u8;
}
__nm_Tstrata_storage_api_ExecuteError::C1(__f0) => {
let mut v_1: Tstrata_storage_api_StoreError;
let mut r_10: u8;
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_storage_api_StoreError::C3(__f0) => {
let mut v_7: Arc<String>;
let mut t_8: Arc<String>;
v_7 = __f0;
t_8 = k_strata_storage_api_writer_FENCED_6bdeae30(0u8);
r_10 = __nm_seq(&*{v_7}, &*{t_8});
}
_ => {
r_10 = 0u8;
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

struct __nm_Ks {
__nm_c00f17f097e031b06: std::cell::RefCell<Option<Tstd_Option_1758e262>>,
__nm_c17757804e274a2b0: std::cell::RefCell<Option<Tstrata_storage_api_jobs_JobState>>,
__nm_c2204d3ecf77bfbc6: std::cell::RefCell<Option<Tstd_Option_bb81b09c>>,
__nm_c25f1a624d5d2fc3f: std::cell::RefCell<Option<Tstrata_storage_api_jobs_RunState>>,
__nm_c2a2c5a5f11fdd175: std::cell::RefCell<Option<Tstd_Option_f6b598a7>>,
__nm_c2a30fd3740517e28: std::cell::RefCell<Option<Tstrata_storage_api_jobs_RunState>>,
__nm_c33b86979123e39ff: std::cell::RefCell<Option<Tstrata_storage_api_jobs_RunState>>,
__nm_c3ad1787428ccb6fc: std::cell::RefCell<Option<Tstd_Option_5a6bc32e>>,
__nm_c3bb7ced1522e0905: std::cell::RefCell<Option<Tstrata_storage_api_jobs_RunState>>,
__nm_c3bf4f62f82770463: std::cell::RefCell<Option<Tstrata_storage_api_jobs_JobState>>,
__nm_c3dd774eb417aaf22: std::cell::RefCell<Option<Tstd_Option_4d7b0abf>>,
__nm_c559b642e83f6aacc: std::cell::RefCell<Option<Tstd_Option_05a0cbd6>>,
__nm_c565af3e4c61071da: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c63f5e9cd3cf54919: std::cell::RefCell<Option<Tstd_Option_e0e5a386>>,
__nm_c6cc507d7b4f9504c: std::cell::RefCell<Option<Tstd_Option_ac97cff9>>,
__nm_c6f03c68a5bee6093: std::cell::RefCell<Option<Tstrata_storage_api_jobs_ExceptionKind>>,
__nm_c770d403ec74dab63: std::cell::RefCell<Option<Tstrata_storage_api_jobs_JobState>>,
__nm_c8600c3c8b8eb535b: std::cell::RefCell<Option<Tstd_Option_ae842b6e>>,
__nm_c93dae5df02689b5f: std::cell::RefCell<Option<Tstrata_storage_api_jobs_JobState>>,
__nm_c98c7ca382314218e: std::cell::RefCell<Option<Tstd_Option_1153bb03>>,
__nm_c9bcadb9c09413aff: std::cell::RefCell<Option<Tstrata_storage_api_jobs_RunState>>,
__nm_ca25a9642b6530492: std::cell::RefCell<Option<Tstrata_storage_api_jobs_ExceptionKind>>,
__nm_ca799df9b03b0820e: std::cell::RefCell<Option<Tstrata_storage_api_jobs_ExceptionKind>>,
__nm_cb4bca52bd40d02c1: std::cell::RefCell<Option<Tstrata_storage_api_jobs_ExceptionKind>>,
__nm_cd211ed725571f6ce: std::cell::RefCell<Option<Tstrata_storage_api_jobs_JobState>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_ceea1db4ce67f94e2: std::cell::RefCell<Option<Tstrata_storage_api_jobs_RunState>>,
__nm_cfc36d44ac55569e3: std::cell::RefCell<Option<Tstrata_storage_api_jobs_RunState>>,
__nm_cfc5efcda40ded5e9: std::cell::RefCell<Option<Tstd_Option_989b34ae>>,
__nm_cff15374f3fbfeda6: std::cell::RefCell<Option<Tstd_Option_7f437f1b>>,
__nm_t00f0be3192317609: std::cell::RefCell<Option<Arc<String>>>,
__nm_t06d1d5d15a9b1b98: std::cell::RefCell<Option<Arc<String>>>,
__nm_t08f0939b59186bba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0ae5442075cc9c47: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1fa436871a926afa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t29aaef0bfcb1b245: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2deeb874230058d3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t33d00a698e6a3a8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3e8cffa892a341e0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t417daba23200927e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t48e9235e618180d9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4d8d73747cd0ce6b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t51426dc2863367d8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t535a0f55f22eda60: std::cell::RefCell<Option<Arc<String>>>,
__nm_t54690585a2e9b22d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t595e92b80d6ae356: std::cell::RefCell<Option<Arc<String>>>,
__nm_t59f30889ddbd4961: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5bf621a2987534dd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5d54c172f6a02bea: std::cell::RefCell<Option<Arc<String>>>,
__nm_t61ae847354062e3e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t68d8f66914d7996f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t692b263c19c0df88: std::cell::RefCell<Option<Arc<String>>>,
__nm_t731b20ce9a75f433: std::cell::RefCell<Option<Arc<String>>>,
__nm_t75419ae57e4af79c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t816ef16cb2c9bfec: std::cell::RefCell<Option<Arc<String>>>,
__nm_t848b31a0ed06d20b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8ab24df8d3752913: std::cell::RefCell<Option<Arc<String>>>,
__nm_t94cb3bd5203e294b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9646b25b8c9603dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t966fa4e1958e7b48: std::cell::RefCell<Option<Arc<String>>>,
__nm_t99be85457d65deaa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9c85dc0ca15ba1a8: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta86023dda24904a6: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc02d3c6b0d7d1be1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc7f6cb6c89f433c9: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc817a3adc1156a35: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcaaab689caf58aff: std::cell::RefCell<Option<Arc<String>>>,
__nm_td204a35362e2c730: std::cell::RefCell<Option<Arc<String>>>,
__nm_tde3bb688a037fa19: std::cell::RefCell<Option<Arc<String>>>,
__nm_tecdf1f8a66dae305: std::cell::RefCell<Option<Arc<String>>>,
__nm_tee8b558a135a9ef7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfa1cbfd4f0c8a3b9: std::cell::RefCell<Option<Arc<String>>>,
k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_StateNeed>>>>,
k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082: std::cell::RefCell<Option<Tstd_Option_1758e262>>,
k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26: std::cell::RefCell<Option<Tstd_Option_1758e262>>,
k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302: std::cell::RefCell<Option<Tstd_Option_1758e262>>,
k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027: std::cell::RefCell<Option<Tstd_Option_1758e262>>,
k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65: std::cell::RefCell<Option<Tstd_Option_05a0cbd6>>,
k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec: std::cell::RefCell<Option<Tstd_Option_05a0cbd6>>,
k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698: std::cell::RefCell<Option<Tstd_Option_05a0cbd6>>,
k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144: std::cell::RefCell<Option<Tstd_Option_05a0cbd6>>,
k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b: std::cell::RefCell<Option<Tstd_Option_05a0cbd6>>,
k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423: std::cell::RefCell<Option<Tstd_Option_ae842b6e>>,
k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a: std::cell::RefCell<Option<Tstd_Option_ae842b6e>>,
k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c: std::cell::RefCell<Option<Tstd_Option_ae842b6e>>,
k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1: std::cell::RefCell<Option<Tstd_Option_ae842b6e>>,
k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d: std::cell::RefCell<Option<Tstd_Option_ae842b6e>>,
k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6: std::cell::RefCell<Option<Tstd_Option_ae842b6e>>,
k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5: std::cell::RefCell<Option<Tstd_Option_ae842b6e>>,
k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194: std::cell::RefCell<Option<Tstd_Tuple2_c0727e14>>,
k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c00f17f097e031b06: std::cell::RefCell::new(None), __nm_c17757804e274a2b0: std::cell::RefCell::new(None), __nm_c2204d3ecf77bfbc6: std::cell::RefCell::new(None), __nm_c25f1a624d5d2fc3f: std::cell::RefCell::new(None), __nm_c2a2c5a5f11fdd175: std::cell::RefCell::new(None), __nm_c2a30fd3740517e28: std::cell::RefCell::new(None), __nm_c33b86979123e39ff: std::cell::RefCell::new(None), __nm_c3ad1787428ccb6fc: std::cell::RefCell::new(None), __nm_c3bb7ced1522e0905: std::cell::RefCell::new(None), __nm_c3bf4f62f82770463: std::cell::RefCell::new(None), __nm_c3dd774eb417aaf22: std::cell::RefCell::new(None), __nm_c559b642e83f6aacc: std::cell::RefCell::new(None), __nm_c565af3e4c61071da: std::cell::RefCell::new(None), __nm_c63f5e9cd3cf54919: std::cell::RefCell::new(None), __nm_c6cc507d7b4f9504c: std::cell::RefCell::new(None), __nm_c6f03c68a5bee6093: std::cell::RefCell::new(None), __nm_c770d403ec74dab63: std::cell::RefCell::new(None), __nm_c8600c3c8b8eb535b: std::cell::RefCell::new(None), __nm_c93dae5df02689b5f: std::cell::RefCell::new(None), __nm_c98c7ca382314218e: std::cell::RefCell::new(None), __nm_c9bcadb9c09413aff: std::cell::RefCell::new(None), __nm_ca25a9642b6530492: std::cell::RefCell::new(None), __nm_ca799df9b03b0820e: std::cell::RefCell::new(None), __nm_cb4bca52bd40d02c1: std::cell::RefCell::new(None), __nm_cd211ed725571f6ce: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_ceea1db4ce67f94e2: std::cell::RefCell::new(None), __nm_cfc36d44ac55569e3: std::cell::RefCell::new(None), __nm_cfc5efcda40ded5e9: std::cell::RefCell::new(None), __nm_cff15374f3fbfeda6: std::cell::RefCell::new(None), __nm_t00f0be3192317609: std::cell::RefCell::new(None), __nm_t06d1d5d15a9b1b98: std::cell::RefCell::new(None), __nm_t08f0939b59186bba: std::cell::RefCell::new(None), __nm_t0ae5442075cc9c47: std::cell::RefCell::new(None), __nm_t1fa436871a926afa: std::cell::RefCell::new(None), __nm_t29aaef0bfcb1b245: std::cell::RefCell::new(None), __nm_t2deeb874230058d3: std::cell::RefCell::new(None), __nm_t33d00a698e6a3a8e: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t3e8cffa892a341e0: std::cell::RefCell::new(None), __nm_t417daba23200927e: std::cell::RefCell::new(None), __nm_t48e9235e618180d9: std::cell::RefCell::new(None), __nm_t4d8d73747cd0ce6b: std::cell::RefCell::new(None), __nm_t51426dc2863367d8: std::cell::RefCell::new(None), __nm_t535a0f55f22eda60: std::cell::RefCell::new(None), __nm_t54690585a2e9b22d: std::cell::RefCell::new(None), __nm_t595e92b80d6ae356: std::cell::RefCell::new(None), __nm_t59f30889ddbd4961: std::cell::RefCell::new(None), __nm_t5bf621a2987534dd: std::cell::RefCell::new(None), __nm_t5d54c172f6a02bea: std::cell::RefCell::new(None), __nm_t61ae847354062e3e: std::cell::RefCell::new(None), __nm_t68d8f66914d7996f: std::cell::RefCell::new(None), __nm_t692b263c19c0df88: std::cell::RefCell::new(None), __nm_t731b20ce9a75f433: std::cell::RefCell::new(None), __nm_t75419ae57e4af79c: std::cell::RefCell::new(None), __nm_t816ef16cb2c9bfec: std::cell::RefCell::new(None), __nm_t848b31a0ed06d20b: std::cell::RefCell::new(None), __nm_t8ab24df8d3752913: std::cell::RefCell::new(None), __nm_t94cb3bd5203e294b: std::cell::RefCell::new(None), __nm_t9646b25b8c9603dc: std::cell::RefCell::new(None), __nm_t966fa4e1958e7b48: std::cell::RefCell::new(None), __nm_t99be85457d65deaa: std::cell::RefCell::new(None), __nm_t9c85dc0ca15ba1a8: std::cell::RefCell::new(None), __nm_ta86023dda24904a6: std::cell::RefCell::new(None), __nm_tc02d3c6b0d7d1be1: std::cell::RefCell::new(None), __nm_tc7f6cb6c89f433c9: std::cell::RefCell::new(None), __nm_tc817a3adc1156a35: std::cell::RefCell::new(None), __nm_tcaaab689caf58aff: std::cell::RefCell::new(None), __nm_td204a35362e2c730: std::cell::RefCell::new(None), __nm_tde3bb688a037fa19: std::cell::RefCell::new(None), __nm_tecdf1f8a66dae305: std::cell::RefCell::new(None), __nm_tee8b558a135a9ef7: std::cell::RefCell::new(None), __nm_tfa1cbfd4f0c8a3b9: std::cell::RefCell::new(None), k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54: std::cell::RefCell::new(None), k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd: std::cell::RefCell::new(None), k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a: std::cell::RefCell::new(None), k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4: std::cell::RefCell::new(None), k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a: std::cell::RefCell::new(None), k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082: std::cell::RefCell::new(None), k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26: std::cell::RefCell::new(None), k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302: std::cell::RefCell::new(None), k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027: std::cell::RefCell::new(None), k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65: std::cell::RefCell::new(None), k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec: std::cell::RefCell::new(None), k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698: std::cell::RefCell::new(None), k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144: std::cell::RefCell::new(None), k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b: std::cell::RefCell::new(None), k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423: std::cell::RefCell::new(None), k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a: std::cell::RefCell::new(None), k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c: std::cell::RefCell::new(None), k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1: std::cell::RefCell::new(None), k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d: std::cell::RefCell::new(None), k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6: std::cell::RefCell::new(None), k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5: std::cell::RefCell::new(None), k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194: std::cell::RefCell::new(None), k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c00f17f097e031b06() -> Tstd_Option_1758e262 { __NM_KS.with(|k| __nm_kget(&k.__nm_c00f17f097e031b06, || Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C0) })) }
#[inline]
fn __nm_c17757804e274a2b0() -> Tstrata_storage_api_jobs_JobState { __NM_KS.with(|k| __nm_kget(&k.__nm_c17757804e274a2b0, || Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) })) }
#[inline]
fn __nm_c2204d3ecf77bfbc6() -> Tstd_Option_bb81b09c { __NM_KS.with(|k| __nm_kget(&k.__nm_c2204d3ecf77bfbc6, || Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) })) }
#[inline]
fn __nm_c25f1a624d5d2fc3f() -> Tstrata_storage_api_jobs_RunState { __NM_KS.with(|k| __nm_kget(&k.__nm_c25f1a624d5d2fc3f, || Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C6) })) }
#[inline]
fn __nm_c2a2c5a5f11fdd175() -> Tstd_Option_f6b598a7 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2a2c5a5f11fdd175, || Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) })) }
#[inline]
fn __nm_c2a30fd3740517e28() -> Tstrata_storage_api_jobs_RunState { __NM_KS.with(|k| __nm_kget(&k.__nm_c2a30fd3740517e28, || Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C0) })) }
#[inline]
fn __nm_c33b86979123e39ff() -> Tstrata_storage_api_jobs_RunState { __NM_KS.with(|k| __nm_kget(&k.__nm_c33b86979123e39ff, || Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C2) })) }
#[inline]
fn __nm_c3ad1787428ccb6fc() -> Tstd_Option_5a6bc32e { __NM_KS.with(|k| __nm_kget(&k.__nm_c3ad1787428ccb6fc, || Tstd_Option_5a6bc32e { v: Arc::new(__nm_Tstd_Option_5a6bc32e::C0) })) }
#[inline]
fn __nm_c3bb7ced1522e0905() -> Tstrata_storage_api_jobs_RunState { __NM_KS.with(|k| __nm_kget(&k.__nm_c3bb7ced1522e0905, || Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C1) })) }
#[inline]
fn __nm_c3bf4f62f82770463() -> Tstrata_storage_api_jobs_JobState { __NM_KS.with(|k| __nm_kget(&k.__nm_c3bf4f62f82770463, || Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C3) })) }
#[inline]
fn __nm_c3dd774eb417aaf22() -> Tstd_Option_4d7b0abf { __NM_KS.with(|k| __nm_kget(&k.__nm_c3dd774eb417aaf22, || Tstd_Option_4d7b0abf { v: Arc::new(__nm_Tstd_Option_4d7b0abf::C0) })) }
#[inline]
fn __nm_c559b642e83f6aacc() -> Tstd_Option_05a0cbd6 { __NM_KS.with(|k| __nm_kget(&k.__nm_c559b642e83f6aacc, || Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C0) })) }
#[inline]
fn __nm_c565af3e4c61071da() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c565af3e4c61071da, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) })) }
#[inline]
fn __nm_c63f5e9cd3cf54919() -> Tstd_Option_e0e5a386 { __NM_KS.with(|k| __nm_kget(&k.__nm_c63f5e9cd3cf54919, || Tstd_Option_e0e5a386 { v: Arc::new(__nm_Tstd_Option_e0e5a386::C0) })) }
#[inline]
fn __nm_c6cc507d7b4f9504c() -> Tstd_Option_ac97cff9 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6cc507d7b4f9504c, || Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) })) }
#[inline]
fn __nm_c6f03c68a5bee6093() -> Tstrata_storage_api_jobs_ExceptionKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c6f03c68a5bee6093, || Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C3) })) }
#[inline]
fn __nm_c770d403ec74dab63() -> Tstrata_storage_api_jobs_JobState { __NM_KS.with(|k| __nm_kget(&k.__nm_c770d403ec74dab63, || Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C2) })) }
#[inline]
fn __nm_c8600c3c8b8eb535b() -> Tstd_Option_ae842b6e { __NM_KS.with(|k| __nm_kget(&k.__nm_c8600c3c8b8eb535b, || Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C0) })) }
#[inline]
fn __nm_c93dae5df02689b5f() -> Tstrata_storage_api_jobs_JobState { __NM_KS.with(|k| __nm_kget(&k.__nm_c93dae5df02689b5f, || Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C4) })) }
#[inline]
fn __nm_c98c7ca382314218e() -> Tstd_Option_1153bb03 { __NM_KS.with(|k| __nm_kget(&k.__nm_c98c7ca382314218e, || Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) })) }
#[inline]
fn __nm_c9bcadb9c09413aff() -> Tstrata_storage_api_jobs_RunState { __NM_KS.with(|k| __nm_kget(&k.__nm_c9bcadb9c09413aff, || Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C5) })) }
#[inline]
fn __nm_ca25a9642b6530492() -> Tstrata_storage_api_jobs_ExceptionKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ca25a9642b6530492, || Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C2) })) }
#[inline]
fn __nm_ca799df9b03b0820e() -> Tstrata_storage_api_jobs_ExceptionKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ca799df9b03b0820e, || Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C0) })) }
#[inline]
fn __nm_cb4bca52bd40d02c1() -> Tstrata_storage_api_jobs_ExceptionKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cb4bca52bd40d02c1, || Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C1) })) }
#[inline]
fn __nm_cd211ed725571f6ce() -> Tstrata_storage_api_jobs_JobState { __NM_KS.with(|k| __nm_kget(&k.__nm_cd211ed725571f6ce, || Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_ceea1db4ce67f94e2() -> Tstrata_storage_api_jobs_RunState { __NM_KS.with(|k| __nm_kget(&k.__nm_ceea1db4ce67f94e2, || Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C4) })) }
#[inline]
fn __nm_cfc36d44ac55569e3() -> Tstrata_storage_api_jobs_RunState { __NM_KS.with(|k| __nm_kget(&k.__nm_cfc36d44ac55569e3, || Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C3) })) }
#[inline]
fn __nm_cfc5efcda40ded5e9() -> Tstd_Option_989b34ae { __NM_KS.with(|k| __nm_kget(&k.__nm_cfc5efcda40ded5e9, || Tstd_Option_989b34ae { v: Arc::new(__nm_Tstd_Option_989b34ae::C0) })) }
#[inline]
fn __nm_cff15374f3fbfeda6() -> Tstd_Option_7f437f1b { __NM_KS.with(|k| __nm_kget(&k.__nm_cff15374f3fbfeda6, || Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) })) }
#[inline]
fn __nm_t00f0be3192317609() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t00f0be3192317609, || Arc::new(String::from("a line without a chain value follows chained lines")))) }
#[inline]
fn __nm_t06d1d5d15a9b1b98() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t06d1d5d15a9b1b98, || Arc::new(String::from("failed")))) }
#[inline]
fn __nm_t08f0939b59186bba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08f0939b59186bba, || Arc::new(String::from("kind")))) }
#[inline]
fn __nm_t0ae5442075cc9c47() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0ae5442075cc9c47, || Arc::new(String::from(", behind the anchored head at line ")))) }
#[inline]
fn __nm_t1fa436871a926afa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1fa436871a926afa, || Arc::new(String::from("AnchorMismatch: line ")))) }
#[inline]
fn __nm_t29aaef0bfcb1b245() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t29aaef0bfcb1b245, || Arc::new(String::from("AnchorMismatch: the chain ends at line ")))) }
#[inline]
fn __nm_t2deeb874230058d3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2deeb874230058d3, || Arc::new(String::from("the line does not hash to its chain value: it, or the line before it, was altered or removed")))) }
#[inline]
fn __nm_t33d00a698e6a3a8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t33d00a698e6a3a8e, || Arc::new(String::from("compensating")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t3e8cffa892a341e0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3e8cffa892a341e0, || Arc::new(String::from("ok")))) }
#[inline]
fn __nm_t417daba23200927e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t417daba23200927e, || Arc::new(String::from("lines ")))) }
#[inline]
fn __nm_t48e9235e618180d9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t48e9235e618180d9, || Arc::new(String::from("cancelled")))) }
#[inline]
fn __nm_t4d8d73747cd0ce6b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4d8d73747cd0ce6b, || Arc::new(String::from("waiting")))) }
#[inline]
fn __nm_t51426dc2863367d8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t51426dc2863367d8, || Arc::new(String::from(":")))) }
#[inline]
fn __nm_t535a0f55f22eda60() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t535a0f55f22eda60, || Arc::new(String::from("event")))) }
#[inline]
fn __nm_t54690585a2e9b22d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t54690585a2e9b22d, || Arc::new(String::from("data")))) }
#[inline]
fn __nm_t595e92b80d6ae356() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t595e92b80d6ae356, || Arc::new(String::from("leased")))) }
#[inline]
fn __nm_t59f30889ddbd4961() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t59f30889ddbd4961, || Arc::new(String::from("entries")))) }
#[inline]
fn __nm_t5bf621a2987534dd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5bf621a2987534dd, || Arc::new(String::from("code")))) }
#[inline]
fn __nm_t5d54c172f6a02bea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5d54c172f6a02bea, || Arc::new(String::from("strata/audit-chain/v1")))) }
#[inline]
fn __nm_t61ae847354062e3e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t61ae847354062e3e, || Arc::new(String::from("the tenant is now written by another writer; nothing was committed, send the request again")))) }
#[inline]
fn __nm_t68d8f66914d7996f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t68d8f66914d7996f, || Arc::new(String::from("sealed:v1:")))) }
#[inline]
fn __nm_t692b263c19c0df88() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t692b263c19c0df88, || Arc::new(String::from("completed")))) }
#[inline]
fn __nm_t731b20ce9a75f433() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t731b20ce9a75f433, || Arc::new(String::from("dead-lettered")))) }
#[inline]
fn __nm_t75419ae57e4af79c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t75419ae57e4af79c, || Arc::new(String::from("scope")))) }
#[inline]
fn __nm_t816ef16cb2c9bfec() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t816ef16cb2c9bfec, || Arc::new(String::from("awaiting-approval")))) }
#[inline]
fn __nm_t848b31a0ed06d20b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t848b31a0ed06d20b, || Arc::new(String::from("held")))) }
#[inline]
fn __nm_t8ab24df8d3752913() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8ab24df8d3752913, || Arc::new(String::from("blind:v1:")))) }
#[inline]
fn __nm_t94cb3bd5203e294b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t94cb3bd5203e294b, || Arc::new(String::from("actor")))) }
#[inline]
fn __nm_t9646b25b8c9603dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9646b25b8c9603dc, || Arc::new(String::from("accounts")))) }
#[inline]
fn __nm_t966fa4e1958e7b48() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t966fa4e1958e7b48, || Arc::new(String::from("audit")))) }
#[inline]
fn __nm_t99be85457d65deaa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t99be85457d65deaa, || Arc::new(String::from("first_break")))) }
#[inline]
fn __nm_t9c85dc0ca15ba1a8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9c85dc0ca15ba1a8, || Arc::new(String::from("; lines ")))) }
#[inline]
fn __nm_ta86023dda24904a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta86023dda24904a6, || Arc::new(String::from("AnchorMismatch")))) }
#[inline]
fn __nm_tc02d3c6b0d7d1be1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc02d3c6b0d7d1be1, || Arc::new(String::from("account")))) }
#[inline]
fn __nm_tc7f6cb6c89f433c9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc7f6cb6c89f433c9, || Arc::new(String::from("ledger.verification")))) }
#[inline]
fn __nm_tc817a3adc1156a35() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc817a3adc1156a35, || Arc::new(String::from("at")))) }
#[inline]
fn __nm_tcaaab689caf58aff() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcaaab689caf58aff, || Arc::new(String::from("running")))) }
#[inline]
fn __nm_td204a35362e2c730() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td204a35362e2c730, || Arc::new(String::from(" to ")))) }
#[inline]
fn __nm_tde3bb688a037fa19() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tde3bb688a037fa19, || Arc::new(String::from("correlation")))) }
#[inline]
fn __nm_tecdf1f8a66dae305() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tecdf1f8a66dae305, || Arc::new(String::from("sequence")))) }
#[inline]
fn __nm_tee8b558a135a9ef7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tee8b558a135a9ef7, || Arc::new(String::from("declined")))) }
#[inline]
fn __nm_tfa1cbfd4f0c8a3b9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfa1cbfd4f0c8a3b9, || Arc::new(String::from("parked")))) }

